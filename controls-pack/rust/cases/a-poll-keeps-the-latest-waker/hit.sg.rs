fn poll(&mut self, cx: &mut Context<'_>) -> Poll<()> {
    if self.waker.is_none() { //~ first-waker-is-kept
        self.waker = Some(cx.waker().clone()); // kept
    }
    self.other.get_or_insert_with(|| cx.waker().clone()); //~ first-waker-is-kept clone-without-reason
    Poll::Pending
}
