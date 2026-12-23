//! R:a-buffer-belongs-to-the-kernel-until-it-completes.
use std::{
    collections::HashMap,
    io, mem,
    sync::{Mutex, PoisonError},
};

/// Buffers of operations that were given up: kept to the end of the process, because the kernel may still write.
static PARKED: Mutex<Vec<Vec<u8>>> = Mutex::new(Vec::new());

/// Whether another completion follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Completion {
    /// The kernel is done with the buffer.
    Last,
    /// `IORING_CQE_F_MORE` is set, as in the first of the two of `SEND_ZC`: the buffer is still in use.
    MoreFollows,
}

/// Owns every buffer that the kernel may still use. The caller gives a buffer away and gets it back with the last
/// completion, so nothing that it can drop frees one early.
#[derive(Debug, Default)]
pub struct InFlight {
    buffers: HashMap<u64, Vec<u8>>,
    next: u64,
}

impl InFlight {
    /// None in flight.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes the buffer and lets `start` give its address, its length and the id to the kernel. The id is the
    /// operation's `user_data`.
    ///
    /// # Errors
    /// When `start` could not submit it: the kernel never saw the address, so the buffer comes back.
    pub fn submit(
        &mut self,
        mut buffer: Vec<u8>,
        start: impl FnOnce(u64, *mut u8, usize) -> io::Result<()>,
    ) -> Result<u64, (Vec<u8>, io::Error)> {
        let id = self.next;
        if let Err(error) = start(id, buffer.as_mut_ptr(), buffer.len()) {
            return Err((buffer, error));
        }
        self.next = self.next.wrapping_add(1);
        let _none: Option<Vec<u8>> = self.buffers.insert(id, buffer);
        Ok(id)
    }

    /// The buffer, once the kernel is done with it.
    ///
    /// # Safety
    /// `completion` comes from the completion with this `user_data`. The answer to a cancel is another one.
    pub unsafe fn complete(&mut self, id: u64, completion: Completion) -> Option<Vec<u8>> {
        match completion {
            Completion::MoreFollows => None,
            Completion::Last => self.buffers.remove(&id),
        }
    }

    /// How many the kernel still has. At shutdown, cancel all and go on until it is 0.
    #[must_use]
    pub fn pending(&self) -> usize {
        self.buffers.len()
    }
}

impl Drop for InFlight {
    fn drop(&mut self) {
        let left = mem::take(&mut self.buffers).into_values();
        PARKED.lock().unwrap_or_else(PoisonError::into_inner).extend(left);
    }
}
