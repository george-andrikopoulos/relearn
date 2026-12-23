unsafe impl<T> Send for Queue<T> {} //~ send-without-a-bound
unsafe impl<'a, T> std::marker::Sync for View<'a, T> {} //~ send-without-a-bound
