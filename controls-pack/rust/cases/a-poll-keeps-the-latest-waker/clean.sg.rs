fn poll(&mut self, cx: &mut Context<'_>) -> Poll<()> {
    match &mut self.waker {
        Some(waker) => waker.clone_from(cx.waker()),
        None => self.waker = Some(cx.waker().clone()), // kept until the event
    }
    Poll::Pending
}
