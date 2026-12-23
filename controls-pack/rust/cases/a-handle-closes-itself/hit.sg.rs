// After youki 5c5cdae, cloud-hypervisor 97c92ac and mio edff846.
struct SerialManager { epoll_fd: RawFd } //~ raw-handle-is-kept
struct Event { handle: HANDLE } //~ raw-handle-is-kept
pub(crate) fn new_socket(domain: i32) -> io::Result<SOCKET> { todo!() } //~ raw-handle-is-kept
