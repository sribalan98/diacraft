//! The connection's socket, whose waits end by the limit set: x11rb waits for a reply, and for room to write, with no end of its own, so a server that stops answering would hold its caller for ever.

use std::io::{ErrorKind, IoSlice};
use std::os::fd::{AsFd, BorrowedFd};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use x11rb::rust_connection::{DefaultStream, PollMode, Stream};
use x11rb::utils::RawFdContainer;

/// The connection's socket, whose waits end by the limit set: x11rb waits for a reply, and for room to write, with no end of its own, so a server that
/// stops answering would hold its caller for ever.
pub(super) struct Bounded {
    socket: DefaultStream,
    limit: Mutex<Instant>,
    /// A wait to write ran out. A request may have been cut short, and what follows it would be read as part of it: the connection is of no more use.
    broken: AtomicBool,
}

impl Bounded {
    pub(super) fn new(socket: DefaultStream, limit: Instant) -> Bounded {
        Bounded { socket, limit: Mutex::new(limit), broken: AtomicBool::new(false) }
    }

    pub(super) fn set_limit(&self, limit: Instant) {
        *self.limit.lock().unwrap_or_else(PoisonError::into_inner) = limit;
    }

    fn limit(&self) -> Instant {
        *self.limit.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn is_broken(&self) -> bool {
        self.broken.load(Ordering::SeqCst)
    }

    fn usable(&self) -> std::io::Result<()> {
        if self.is_broken() { Err(std::io::Error::new(ErrorKind::BrokenPipe, "a request was cut short")) } else { Ok(()) }
    }
}

impl AsFd for Bounded {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.socket.as_fd()
    }
}

impl Stream for Bounded {
    fn poll(&self, mode: PollMode) -> std::io::Result<()> {
        self.usable()?;
        let writing = mode.writable();
        loop {
            let left = self.limit().saturating_duration_since(Instant::now());
            // Past the limit nothing is waited for: a reply is late however many events keep coming, and a write goes on only while it can at once.
            if left.is_zero() && !writing {
                return Err(ErrorKind::TimedOut.into());
            }
            let mut flags = if writing { PollFlags::OUT } else { PollFlags::empty() };
            if mode.readable() && !left.is_zero() {
                flags |= PollFlags::IN;
            }
            let timeout = Timespec::try_from(left).map_err(|_| std::io::Error::other("the wait is too long"))?;
            match poll(&mut [PollFd::new(&self.socket, flags)], Some(&timeout)) {
                Ok(0) => {
                    if writing {
                        self.broken.store(true, Ordering::SeqCst);
                    }
                    return Err(ErrorKind::TimedOut.into());
                }
                // Errors of the socket are for the read or the write that follows to say.
                Ok(_) => return Ok(()),
                Err(rustix::io::Errno::INTR) => {}
                Err(why) => return Err(why.into()),
            }
        }
    }

    fn read(&self, buffer: &mut [u8], fds: &mut Vec<RawFdContainer>) -> std::io::Result<usize> {
        self.usable()?;
        self.socket.read(buffer, fds)
    }

    fn write(&self, buffer: &[u8], fds: &mut Vec<RawFdContainer>) -> std::io::Result<usize> {
        self.usable()?;
        self.socket.write(buffer, fds)
    }

    fn write_vectored(&self, buffers: &[IoSlice<'_>], fds: &mut Vec<RawFdContainer>) -> std::io::Result<usize> {
        self.usable()?;
        self.socket.write_vectored(buffers, fds)
    }
}
