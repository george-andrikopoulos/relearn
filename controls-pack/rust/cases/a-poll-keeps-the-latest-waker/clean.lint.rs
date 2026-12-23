use held::waker::WakerSlot;
use std::task::{Context, Poll};
pub fn poll(ready: bool, waker: &mut WakerSlot, cx: &Context<'_>) -> Poll<()> {
    if ready { Poll::Ready(()) } else { waker.park(cx) }
}
