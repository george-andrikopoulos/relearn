//! The shapes with no code to share: copy the shape and not the names.
//! R:newtype-liberally, R:typestate-for-protocols, R:typestate-builder-for-required-fields, R:seal-closed-trait-sets,
//! R:must-use-on-consequential-returns, R:parse-dont-validate, R:errors-name-what-failed.
use crate::numbers::{NumberError, parse_in};
use std::marker::PhantomData;

/// A witness: whoever holds a `Port` need not check it again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Port(u16);
impl Port {
    /// The only way to make one.
    ///
    /// # Errors
    /// Says whether it was no number or no port, and what it was.
    pub fn parse(text: &str) -> Result<Self, NumberError> {
        parse_in(text, &(1..=u16::MAX)).map(Self)
    }
    /// The number.
    #[must_use]
    pub const fn get(self) -> u16 {
        self.0
    }
}

/// One unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Miles(f64);
/// The other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kilometers(f64);
impl Miles {
    /// From a number.
    #[must_use]
    pub const fn new(value: f64) -> Self { // money-scan: measured
        Self(value)
    }
}
impl Kilometers {
    /// From a number.
    #[must_use]
    pub const fn new(value: f64) -> Self { // money-scan: measured
        Self(value)
    }
}
/// Takes miles.
#[must_use]
pub const fn trip(distance: Miles) -> f64 {
    distance.0
}
const _: () = assert!(size_of::<Miles>() == size_of::<f64>()); // R:verify-the-abstraction-compiled-away: the size only

/// The first stage.
#[derive(Debug)]
pub struct Connected(());
/// The second.
#[derive(Debug)]
pub struct Authenticated(());
/// A connection in the stage `S`.
#[derive(Debug)]
#[must_use]
pub struct Connection<S> {
    sent: usize,
    stage: PhantomData<S>,
}
impl Connection<Connected> {
    /// Opens it.
    pub const fn open() -> Self {
        Self { sent: 0, stage: PhantomData }
    }
    /// Consumes the first stage.
    pub const fn authenticate(self) -> Connection<Authenticated> {
        Connection { sent: self.sent, stage: PhantomData }
    }
}
impl Connection<Authenticated> {
    /// Exists only here.
    #[must_use]
    pub const fn send(&mut self, message: &[u8]) -> usize {
        self.sent = self.sent.saturating_add(message.len());
        self.sent
    }
}

/// Not set.
#[derive(Debug)]
pub struct Missing(());
/// Set.
#[derive(Debug)]
pub struct Present(());
/// Builds a [`Server`].
#[derive(Debug)]
#[must_use]
pub struct ServerBuilder<Host> {
    host: String,
    state: PhantomData<Host>,
}
/// The product.
#[derive(Debug)]
#[must_use]
pub struct Server {
    host: String,
}
impl Server {
    /// Starts with nothing set.
    pub const fn builder() -> ServerBuilder<Missing> {
        ServerBuilder { host: String::new(), state: PhantomData }
    }
    /// Its host.
    #[must_use]
    pub fn host(&self) -> &str {
        &self.host
    }
}
impl ServerBuilder<Missing> {
    /// Sets the host.
    pub fn host(self, host: impl Into<String>) -> ServerBuilder<Present> {
        ServerBuilder { host: host.into(), state: PhantomData }
    }
}
impl ServerBuilder<Present> {
    /// Exists only when the host is set.
    pub fn build(self) -> Server {
        Server { host: self.host }
    }
}

mod private {
    pub trait Sealed {}
}
/// A closed family.
pub trait UnitKind: private::Sealed {
    /// `.service` and the like.
    fn suffix() -> &'static str;
}
/// Its only member.
#[derive(Debug)]
#[non_exhaustive]
pub struct Service;
impl private::Sealed for Service {}
impl UnitKind for Service {
    fn suffix() -> &'static str {
        ".service"
    }
}

/// The attribute is on the type, so every function that returns one has it.
#[must_use = "the charge may have failed"]
#[derive(Debug)]
pub struct Receipt(());
/// Charges.
pub const fn charge() -> Receipt {
    Receipt(())
}

/// R:a-macro-names-its-paths-in-full. The first `Ok` of several.
#[macro_export]
macro_rules! first_ok {
    ($($e:expr),+ $(,)?) => {
        ::core::option::Option::None$(.or_else(|| $e.ok()))+
    };
}
