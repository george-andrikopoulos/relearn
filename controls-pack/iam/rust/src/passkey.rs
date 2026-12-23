//! R:a-passkey-is-two-factors-only-with-uv, R:phishing-resistant-means-origin-bound,
//! R:recovery-is-the-weakest-authenticator.
//! A maintained library checks the ceremony (R:a-webauthn-ceremony-is-verified-server-side). Call [`Assertion::checked`]
//! in one place, with the flags of the authenticator data whose signature that library verified.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Flags(u8);
impl Flags {
    #[must_use]
    pub fn of(byte: u8) -> Self {
        Self(byte)
    }
    #[must_use]
    pub fn user_present(self) -> bool {
        self.0 & 1 != 0
    }
    #[must_use]
    pub fn user_verified(self) -> bool {
        self.0 & 4 != 0
    }
}

/// What a sign-in proved. Only the last two are bound to the origin.
#[derive(Debug)]
pub enum Proof {
    Password,
    /// A password with something that a false site can pass on: a code by SMS or TOTP, a push, a link by mail.
    Relayable,
    /// A touch: something they have.
    Touch(Assertion),
    /// Something they have, unlocked by something they know or are.
    Passkey(UserVerified),
}
#[derive(Debug)]
pub struct Assertion {
    account: u64,
    flags: Flags,
}
/// Let high-value actions take one. Neither a code nor a touch makes it.
#[derive(Debug)]
pub struct UserVerified(Assertion);

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("sign in with a passkey")]
pub struct TooWeak;

impl Assertion {
    pub fn checked(account: u64, flags: Flags) -> Result<Self, TooWeak> {
        if flags.user_present() { Ok(Self { account, flags }) } else { Err(TooWeak) }
    }
    #[must_use]
    pub fn proof(self) -> Proof {
        if self.flags.user_verified() { Proof::Passkey(UserVerified(self)) } else { Proof::Touch(self) }
    }
}
impl UserVerified {
    #[must_use]
    pub fn account(&self) -> u64 {
        self.0.account
    }
}

/// Whether the account has a passkey. Then no weaker way leads in, and recovery is one of the ways.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enrolled {
    PasswordOnly,
    Passkey,
}
/// Let the function that starts a session take one, from every way in.
#[derive(Debug)]
pub struct MayEnter(());
pub fn enter(enrolled: Enrolled, proof: &Proof) -> Result<MayEnter, TooWeak> {
    match (enrolled, proof) {
        (_, Proof::Passkey(_)) | (Enrolled::PasswordOnly, Proof::Password | Proof::Relayable | Proof::Touch(_)) => Ok(MayEnter(())),
        (Enrolled::Passkey, Proof::Password | Proof::Relayable | Proof::Touch(_)) => Err(TooWeak),
    }
}
