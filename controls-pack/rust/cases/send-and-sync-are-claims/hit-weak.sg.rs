// After parking_lot 4c00d62, futures-rs d883643 and rtic 7790845.
unsafe impl<'a, R: RawMutex + 'a, T: ?Sized + 'a> Send for MappedMutexGuard<'a, R, T> where R::GuardMarker: Send {} //~ send-without-a-bound
unsafe impl<Fut: Send> Send for IterPinRef<'_, Fut> {} //~ send-without-a-bound
unsafe impl<T: Copy> Sync for Signal<T> {} //~ send-without-a-bound
