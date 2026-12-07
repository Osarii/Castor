use std::{
    ffi::{c_char, c_void},
    ptr::null_mut,
};

const DOMINIO_USUARIO: i32 = 0;
const ITEM_NO_ENCONTRADO: i32 = -25300;

#[link(name = "Security", kind = "framework")]
unsafe extern "C" {
    fn SecKeychainCopyDomainDefault(dominio: i32, llavero: *mut *mut c_void) -> i32;
    fn SecKeychainFindGenericPassword(
        llavero: *const c_void,
        servicio_largo: u32,
        servicio: *const c_char,
        usuario_largo: u32,
        usuario: *const c_char,
        clave_largo: *mut u32,
        clave: *mut *mut c_void,
        item: *mut *mut c_void,
    ) -> i32;
    fn SecKeychainItemDelete(item: *mut c_void) -> i32;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(referencia: *const c_void);
}

fn error(estado: i32) -> String {
    format!("No se pudo retirar la entrada del llavero (estado {estado})")
}

pub(super) fn borrar_sin_leer(servicio: &str, usuario: &str) -> Result<(), String> {
    let mut llavero = null_mut();
    let mut item = null_mut();
    // Las cadenas permanecen válidas durante la búsqueda. Las referencias retenidas se liberan aquí.
    let estado = unsafe {
        let estado = SecKeychainCopyDomainDefault(DOMINIO_USUARIO, &mut llavero);
        if estado != 0 {
            return Err(error(estado));
        }
        // keyring recupera la contraseña al borrar. Aquí pedimos solamente la referencia del ítem.
        let estado = SecKeychainFindGenericPassword(
            llavero,
            servicio.len() as u32,
            servicio.as_ptr().cast(),
            usuario.len() as u32,
            usuario.as_ptr().cast(),
            null_mut(),
            null_mut(),
            &mut item,
        );
        CFRelease(llavero);
        if estado == 0 {
            let estado = SecKeychainItemDelete(item);
            CFRelease(item);
            estado
        } else {
            estado
        }
    };
    match estado {
        0 | ITEM_NO_ENCONTRADO => Ok(()),
        estado => Err(error(estado)),
    }
}
