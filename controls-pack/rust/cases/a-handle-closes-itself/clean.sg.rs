struct SerialManager { epoll_fd: OwnedFd }
struct Event { handle: OwnedHandle, retries: i32 }
pub(crate) fn new_socket(domain: i32) -> io::Result<OwnedSocket> { todo!() }
fn wait_on(fd: BorrowedFd<'_>) -> io::Result<i32> { todo!() }
