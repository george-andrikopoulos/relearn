//! R:a-lagging-receiver-is-not-a-closed-one.
use tokio::sync::broadcast::{Receiver, error::RecvError};

/// What a broadcast receiver has to tell. `while let Ok(..)` does not compile against it.
#[derive(Debug, PartialEq, Eq)]
#[must_use = "a missed message has to be handled"]
pub enum Next<T> {
    /// A message.
    Item(T),
    /// This many are lost: load the whole state again.
    Missed(u64),
    /// Every sender is gone.
    Closed,
}

/// A broadcast receiver that keeps the two errors apart.
#[derive(Debug)]
pub struct Events<T>(Receiver<T>);

impl<T: Clone> Events<T> {
    /// Around the receiver that `subscribe` gave.
    #[must_use]
    pub const fn new(inner: Receiver<T>) -> Self {
        Self(inner)
    }

    /// Waits for the next of the three.
    pub async fn next(&mut self) -> Next<T> {
        #[expect(clippy::disallowed_methods, reason = "the one place that reads it")]
        match self.0.recv().await {
            Ok(item) => Next::Item(item),
            Err(RecvError::Lagged(missed)) => Next::Missed(missed),
            Err(RecvError::Closed) => Next::Closed,
        }
    }
}
