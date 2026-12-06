// Solo controla la vista de cambios en vivo. La auditoría obtiene su propio diff.
#[cfg(target_os = "macos")]
mod macos {
    use std::{
        ffi::{c_char, c_void, CString},
        os::unix::ffi::OsStrExt,
        path::Path,
        ptr,
        sync::{Arc, atomic::{AtomicBool, Ordering}},
    };

    type Ref = *const c_void;
    type Info = *mut c_void;
    type Retener = unsafe extern "C" fn(Ref) -> Ref;
    type Liberar = unsafe extern "C" fn(Ref);
    type Callback = unsafe extern "C" fn(Ref, Info, usize, Info, *const u32, *const u64);

    #[repr(C)]
    struct Contexto {
        version: isize,
        info: Info,
        retener: Retener,
        liberar: Liberar,
        descripcion: Option<unsafe extern "C" fn(Ref) -> Ref>,
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        static kCFTypeArrayCallBacks: c_void;
        fn CFStringCreateWithFileSystemRepresentation(allocator: Ref, path: *const c_char) -> Ref;
        fn CFArrayCreate(allocator: Ref, values: *const Ref, count: isize, callbacks: Ref) -> Ref;
        fn CFRelease(value: Ref);
    }

    #[link(name = "CoreServices", kind = "framework")]
    unsafe extern "C" {
        fn FSEventStreamCreate(allocator: Ref, callback: Callback, context: *mut Contexto,
            paths: Ref, since: u64, latency: f64, flags: u32) -> Ref;
        fn FSEventStreamSetDispatchQueue(stream: Ref, queue: Ref);
        fn FSEventStreamStart(stream: Ref) -> u8;
        fn FSEventStreamStop(stream: Ref);
        fn FSEventStreamInvalidate(stream: Ref);
        fn FSEventStreamRelease(stream: Ref);
        fn dispatch_get_global_queue(identifier: isize, flags: usize) -> Ref;
    }

    unsafe extern "C" fn retener(info: Ref) -> Ref {
        unsafe { Arc::increment_strong_count(info.cast::<AtomicBool>()) };
        info
    }

    unsafe extern "C" fn liberar(info: Ref) {
        unsafe { Arc::decrement_strong_count(info.cast::<AtomicBool>()) };
    }

    unsafe extern "C" fn avisar(_: Ref, info: Info, _: usize, _: Info, _: *const u32, _: *const u64) {
        unsafe { &*info.cast::<AtomicBool>() }.store(true, Ordering::Release);
    }

    pub(super) struct Vigilante {
        stream: Ref,
        cambio: Arc<AtomicBool>,
    }

    impl Vigilante {
        pub(super) fn iniciar(ruta: &Path) -> Option<Self> {
            let ruta = CString::new(ruta.as_os_str().as_bytes()).ok()?;
            let cambio = Arc::new(AtomicBool::new(true));
            let mut contexto = Contexto {
                version: 0, info: Arc::as_ptr(&cambio).cast_mut().cast(),
                retener, liberar, descripcion: None,
            };
            // CoreServices retiene el contexto mientras pueda entregar eventos.
            unsafe {
                let ruta = CFStringCreateWithFileSystemRepresentation(ptr::null(), ruta.as_ptr());
                if ruta.is_null() { return None; }
                let rutas = CFArrayCreate(ptr::null(), &ruta, 1, ptr::addr_of!(kCFTypeArrayCallBacks));
                CFRelease(ruta);
                if rutas.is_null() { return None; }
                let stream = FSEventStreamCreate(ptr::null(), avisar, &mut contexto, rutas, u64::MAX, 0.2, 0x2);
                CFRelease(rutas);
                if stream.is_null() { return None; }
                FSEventStreamSetDispatchQueue(stream, dispatch_get_global_queue(0, 0));
                if FSEventStreamStart(stream) == 0 {
                    FSEventStreamInvalidate(stream);
                    FSEventStreamRelease(stream);
                    return None;
                }
                Some(Self { stream, cambio })
            }
        }

        pub(super) fn cambio(&self) -> bool {
            self.cambio.swap(false, Ordering::AcqRel)
        }
    }

    impl Drop for Vigilante {
        fn drop(&mut self) {
            unsafe {
                FSEventStreamStop(self.stream);
                FSEventStreamInvalidate(self.stream);
                FSEventStreamRelease(self.stream);
            }
        }
    }
}

use std::{path::Path, time::{Duration, Instant}};

pub(super) struct CambiosWorktree {
    #[cfg(target_os = "macos")]
    vigilante: Option<macos::Vigilante>,
    ultima: Option<Instant>,
}

impl CambiosWorktree {
    pub(super) fn nuevo(_ruta: &Path) -> Self {
        Self {
            #[cfg(target_os = "macos")]
            vigilante: macos::Vigilante::iniciar(_ruta),
            ultima: None,
        }
    }

    pub(super) fn leer_diff(&mut self, terminado: bool) -> bool {
        if terminado { return true; }
        #[cfg(target_os = "macos")]
        if let Some(vigilante) = &self.vigilante { return vigilante.cambio(); }
        if self.ultima.is_some_and(|ultima| ultima.elapsed() < Duration::from_secs(2)) { return false; }
        self.ultima = Some(Instant::now());
        true
    }
}
