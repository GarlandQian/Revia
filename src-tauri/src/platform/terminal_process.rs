use portable_pty::Child;
use std::io;

pub(crate) struct TerminalProcess {
    #[cfg(windows)]
    handle: std::os::windows::io::OwnedHandle,
    #[cfg(not(windows))]
    killer: Box<dyn portable_pty::ChildKiller + Send + Sync>,
}

impl TerminalProcess {
    pub(crate) fn new(child: &dyn Child) -> io::Result<Self> {
        #[cfg(windows)]
        {
            use std::os::windows::io::BorrowedHandle;

            let raw = child.as_raw_handle().ok_or_else(|| io::Error::other("missing PTY process handle"))?;
            // The child owns the original handle throughout this borrow.
            let handle = unsafe { BorrowedHandle::borrow_raw(raw) }.try_clone_to_owned()?;
            Ok(Self { handle })
        }
        #[cfg(not(windows))]
        {
            Ok(Self { killer: child.clone_killer() })
        }
    }

    pub(crate) fn terminate(&mut self) -> io::Result<()> {
        #[cfg(windows)]
        {
            use std::os::windows::io::{AsRawHandle, RawHandle};

            #[link(name = "kernel32")]
            unsafe extern "system" {
                fn TerminateProcess(process: RawHandle, exit_code: u32) -> i32;
                fn WaitForSingleObject(handle: RawHandle, millis: u32) -> u32;
            }
            // portable-pty 0.9.0 inverts the Win32 success check in WinChildKiller.
            let handle = self.handle.as_raw_handle();
            if unsafe { TerminateProcess(handle, 1) } != 0 {
                return Ok(());
            }
            let error = io::Error::last_os_error();
            // A shell may have already exited before the waiter publishes its status.
            if unsafe { WaitForSingleObject(handle, 0) } == 0 {
                return Ok(());
            }
            Err(error)
        }
        #[cfg(not(windows))]
        {
            self.killer.kill()
        }
    }
}
