//! R:a-secret-is-compared-in-constant-time. No `PartialEq`, no `Display`, no `Deref`: `==` does not compile.
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

pub struct Secret(Vec<u8>);

impl Secret {
    #[must_use]
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }
    /// 256 random bits from the system.
    pub fn random() -> Result<Self, getrandom::Error> {
        let mut b = [0; 32];
        getrandom::fill(&mut b)?;
        Ok(Self(b.to_vec()))
    }
    /// Both sides are hashed first, so a different length is only another wrong answer.
    #[must_use]
    pub fn matches(&self, given: &[u8]) -> bool {
        Sha256::digest(&self.0).ct_eq(&Sha256::digest(given)).into()
    }
    /// To store.
    #[must_use]
    pub fn hash(&self) -> [u8; 32] {
        Sha256::digest(&self.0).into()
    }
    /// To send to its owner, once.
    #[must_use]
    pub fn reveal_hex(&self) -> String {
        self.0.iter().map(|b| format!("{b:02x}")).collect()
    }
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret(..)")
    }
}
