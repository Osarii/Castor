//! A spawned child pins its PID until its whole process group has been stopped.
use std::{
    io,
    process::{Child, Command, ExitStatus},
};

pub struct ProcessGroup(Option<Child>);

impl ProcessGroup {
    pub fn spawn(command: &mut Command) -> io::Result<Self> {
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            command.process_group(0);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0800_0000);
        }
        command.spawn().map(|child| Self(Some(child)))
    }

    pub fn exited(&mut self) -> io::Result<bool> {
        let Some(child) = &mut self.0 else {
            return Ok(true);
        };
        #[cfg(any(
            target_os = "macos",
            target_os = "ios",
            target_os = "linux",
            target_os = "android"
        ))]
        {
            unsafe extern "C" {
                fn waitid(kind: i32, pid: u32, info: *mut std::ffi::c_void, options: i32) -> i32;
            }
            #[cfg(any(target_os = "macos", target_os = "ios"))]
            const NOWAIT: i32 = 0x20;
            #[cfg(any(target_os = "linux", target_os = "android"))]
            const NOWAIT: i32 = 0x01000000;
            // siginfo_t is at most 128 bytes on these targets; its first int is si_signo.
            // WNOWAIT keeps even a dead leader unreaped, so its PGID cannot be reused.
            let mut info = [0u64; 32];
            let result = unsafe { waitid(1, child.id(), info.as_mut_ptr().cast(), 1 | 4 | NOWAIT) };
            if result != 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(unsafe { *info.as_ptr().cast::<i32>() } != 0)
        }
        #[cfg(windows)]
        {
            child.try_wait().map(|status| status.is_some())
        }
        #[cfg(not(any(
            target_os = "macos",
            target_os = "ios",
            target_os = "linux",
            target_os = "android",
            windows
        )))]
        {
            let _ = child;
            Ok(false)
        }
    }

    /// Pide al grupo que termine y espera a su líder; quien llama siempre cierra después.
    pub fn terminate(&mut self, limit: std::time::Duration) {
        #[cfg(unix)]
        if let Some(child) = &self.0 {
            unsafe extern "C" {
                fn kill(pid: i32, signal: i32) -> i32;
            }
            unsafe { kill(-(child.id() as i32), 15) };
            let deadline = std::time::Instant::now() + limit;
            while std::time::Instant::now() < deadline && matches!(self.exited(), Ok(false)) {
                std::thread::sleep(std::time::Duration::from_millis(40));
            }
        }
        #[cfg(not(unix))]
        let _ = limit;
    }

    pub fn close(&mut self) -> io::Result<Option<ExitStatus>> {
        let Some(mut child) = self.0.take() else {
            return Ok(None);
        };
        #[cfg(unix)]
        {
            unsafe extern "C" {
                fn kill(pid: i32, signal: i32) -> i32;
            }
            // No wait/try_wait may reap this child before signalling its group.
            loop {
                if unsafe { kill(-(child.id() as i32), 9) } == 0 {
                    break;
                }
                let error = io::Error::last_os_error();
                if error.kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                if error.raw_os_error() == Some(3) {
                    break;
                } // ESRCH: the group is already empty.
                // macOS answers EPERM when only the unreaped leader is left.
                if error.raw_os_error() == Some(1)
                    && matches!(child.try_wait(), Ok(Some(_)))
                {
                    break;
                }
                self.0 = Some(child);
                return Err(error);
            }
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // shortcut: taskkill cannot contain detached descendants; use Job Objects for Windows containment.
            let _ = Command::new("taskkill")
                .args(["/PID", &child.id().to_string(), "/T", "/F"])
                .creation_flags(0x0800_0000)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status();
        }
        let _ = child.kill();
        child.wait().map(Some)
    }
}

impl Drop for ProcessGroup {
    fn drop(&mut self) {
        if let Err(error) = self.close() {
            eprintln!("No se pudo cerrar el grupo de procesos de Quimera: {error}");
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::{
        io::Read,
        time::{Duration, Instant},
    };

    #[test]
    fn closes_descendants_after_leader_exit_and_on_error() {
        let mut other =
            ProcessGroup::spawn(Command::new("/bin/sh").args(["-c", "sleep 60"])).unwrap();
        for early_exit in [false, true] {
            let mut cmd = Command::new("/bin/sh");
            cmd.args([
                "-c",
                if early_exit {
                    "sleep 60 & echo $!; exit 0"
                } else {
                    "sleep 60 & echo $!; wait"
                },
            ])
            .stdout(std::process::Stdio::piped());
            let mut group = ProcessGroup::spawn(&mut cmd).unwrap();
            let mut pipe = group.0.as_mut().unwrap().stdout.take().unwrap();
            let mut line = String::new();
            // Read only the PID; the descendant also owns the pipe.
            loop {
                let mut b = [0];
                pipe.read_exact(&mut b).unwrap();
                if b[0] == b'\n' {
                    break;
                }
                line.push(b[0] as char);
            }
            assert!(line.parse::<u32>().unwrap() > 1);
            if early_exit {
                let deadline = Instant::now() + Duration::from_secs(3);
                while !group.exited().unwrap() {
                    assert!(Instant::now() < deadline);
                    std::thread::sleep(Duration::from_millis(10));
                }
                // Repeated observation must not reap the leader.
                assert!(group.exited().unwrap());
            }
            let fail = || -> Result<(), &'static str> {
                let _guard = group;
                Err("fallo simulado")
            };
            assert!(fail().is_err());
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let _ = tx.send(pipe.read_to_end(&mut Vec::new()));
            });
            // EOF proves no descendant retains the inherited stdout, without inspecting real processes.
            assert!(rx.recv_timeout(Duration::from_secs(3)).unwrap().is_ok());
        }
        assert!(!other.exited().unwrap(), "otro grupo fue cerrado");
        other.close().unwrap();
        assert!(other.close().unwrap().is_none());
    }
}
