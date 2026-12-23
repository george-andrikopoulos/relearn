//! R:send-and-sync-are-claims. The decision, written where the compiler reads it.

/// `const _: () = is_send::<Buffer<u8>>();` stops compiling when the type is no longer `Send`.
pub const fn is_send<T: Send>() {}
/// The same for `Sync`.
pub const fn is_sync<T: Sync>() {}

/// Fails to compile when the type IS `Send`: `never_send!(Window);`
#[macro_export]
macro_rules! never_send {
    ($t:ty) => {
        const _: fn() = || {
            trait Ambiguous<A> {
                fn check() {}
            }
            struct Yes;
            impl<T: ?::core::marker::Sized> Ambiguous<()> for T {}
            impl<T: ?::core::marker::Sized + ::core::marker::Send> Ambiguous<Yes> for T {}
            let _: fn() = <$t as Ambiguous<_>>::check;
        };
    };
}
