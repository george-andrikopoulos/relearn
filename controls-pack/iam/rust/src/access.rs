//! R:authorization-is-per-object-and-fails-closed, R:a-principal-is-one-human-or-one-workload,
//! R:standing-privilege-is-elevation-that-expires, R:a-grant-ends-when-its-reason-ends
use std::marker::PhantomData;
use time::{Duration, OffsetDateTime};

/// Who asks. `match` it without `_`: a place that only a person may use then says so.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Principal {
    Human(HumanId),
    Workload(WorkloadId),
}
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HumanId(u64);
impl HumanId {
    #[must_use]
    pub fn new(id: u64) -> Self {
        Self(id)
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct WorkloadId(String);
impl WorkloadId {
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self(name.into())
    }
}

/// The actions. One type each, so the right to read is not the right to change.
#[derive(Debug)]
pub struct Read;
#[derive(Debug)]
pub struct Change;

/// The answer of the policy. There is no `Unknown`: an error is an `Err`, and it gives nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Allow,
    Deny,
}
/// Says who may do `A` to a `T`. With no implementation for the pair, that action does not compile.
pub trait Policy<A, T> {
    type Error;
    fn decide(&self, who: &Principal, what: &T) -> Result<Decision, Self::Error>;
}

/// A `T` just loaded, which nobody may see yet: it has no getter. Let the store return this and nothing else.
pub struct Unchecked<T>(T);
/// A `T` to which this principal was allowed to do `A`.
#[derive(Debug)]
pub struct Allowed<A, T>(T, PhantomData<A>);

/// One answer for "does not exist", "is not yours" and "the policy could not say".
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("not found")]
pub struct NotFound;

impl<T> Unchecked<T> {
    #[must_use]
    pub fn loaded(row: T) -> Self {
        Self(row)
    }
    pub fn check<A, P: Policy<A, T>>(self, policy: &P, who: &Principal) -> Result<Allowed<A, T>, NotFound> {
        match policy.decide(who, &self.0) {
            Ok(Decision::Allow) => Ok(Allowed(self.0, PhantomData)),
            Ok(Decision::Deny) | Err(_) => Err(NotFound),
        }
    }
}
impl<A, T> Allowed<A, T> {
    #[must_use]
    pub fn get(&self) -> &T {
        &self.0
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum NotGranted {
    #[error("say why")]
    NoReason,
    #[error("at most {} hours", Elevation::LONGEST.whole_hours())]
    TooLong,
}
/// Why somebody has more than their role gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reason(String);
impl Reason {
    pub fn parse(text: &str) -> Result<Self, NotGranted> {
        if text.trim().is_empty() { Err(NotGranted::NoReason) } else { Ok(Self(text.trim().to_owned())) }
    }
}

/// A right that ends by itself. There is no permanent one, and [`Elevated`] is made only by asking the time.
#[derive(Debug)]
pub struct Elevation {
    who: HumanId,
    reason: Reason,
    until: OffsetDateTime,
}
/// Let each administrative function take one.
#[derive(Debug)]
pub struct Elevated<'a>(&'a Elevation);
impl Elevation {
    pub const LONGEST: Duration = Duration::hours(8);
    pub fn grant(who: HumanId, reason: Reason, now: OffsetDateTime, lasts: Duration) -> Result<Self, NotGranted> {
        if lasts > Self::LONGEST || !lasts.is_positive() { Err(NotGranted::TooLong) } else { Ok(Self { who, reason, until: now + lasts }) }
    }
    #[must_use]
    pub fn at(&self, now: OffsetDateTime) -> Option<Elevated<'_>> {
        (now < self.until).then_some(Elevated(self))
    }
}
impl Elevated<'_> {
    /// For the audit log.
    #[must_use]
    pub fn who_and_why(&self) -> (&HumanId, &str) {
        (&self.0.who, &self.0.reason.0)
    }
}
