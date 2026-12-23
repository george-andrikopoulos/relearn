unsafe impl<'a, R: RawMutex + 'a, T: ?Sized + Send + 'a> Send for MappedMutexGuard<'a, R, T> where R::GuardMarker: Send {}
unsafe impl<Fut: Sync> Send for IterPinRef<'_, Fut> {}
unsafe impl<Fut: Send> Send for IterPinMut<'_, Fut> {}
unsafe impl<T: ?Sized> Send for Shared<T> where T: Send + Sync {}
unsafe impl<T: Send> Sync for Mutex<T> {}
