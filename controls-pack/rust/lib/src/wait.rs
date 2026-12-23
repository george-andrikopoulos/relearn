//! R:every-outside-wait-has-a-deadline, R:an-interval-catches-up-in-a-burst, R:shutdown-waits-for-what-was-started.
use std::{
    future::Future as _,
    io,
    pin::Pin,
    task::{Context, Poll, ready},
    time::Duration,
};
use tokio::{
    io::{AsyncRead, AsyncWrite, ReadBuf},
    net::{TcpStream, ToSocketAddrs},
    time::{Interval, MissedTickBehavior, Sleep, sleep, timeout},
};

/// An interval that says what it does after a stall.
#[must_use]
pub fn every(period: Duration, after_a_stall: MissedTickBehavior) -> Interval {
    #[expect(clippy::disallowed_methods, reason = "the one place, and it sets the behaviour")]
    let mut interval = tokio::time::interval(period);
    interval.set_missed_tick_behavior(after_a_stall);
    interval
}

/// A stream on which no single read or write waits longer than `limit`.
#[derive(Debug)]
pub struct Timed<S> {
    inner: S,
    limit: Duration,
    reading: Option<Pin<Box<Sleep>>>,
    writing: Option<Pin<Box<Sleep>>>,
}

fn limited<T>(
    answer: Poll<io::Result<T>>,
    limit: Duration,
    timer: &mut Option<Pin<Box<Sleep>>>,
    cx: &mut Context<'_>,
) -> Poll<io::Result<T>> {
    if answer.is_ready() {
        *timer = None;
        return answer;
    }
    ready!(timer.get_or_insert_with(|| Box::pin(sleep(limit))).as_mut().poll(cx));
    *timer = None;
    Poll::Ready(Err(io::Error::new(io::ErrorKind::TimedOut, format!("no answer in {limit:?}"))))
}

impl<S> Timed<S> {
    /// Around any stream.
    pub const fn new(inner: S, limit: Duration) -> Self {
        Self { inner, limit, reading: None, writing: None }
    }
}

impl<S: AsyncRead + Unpin> AsyncRead for Timed<S> {
    fn poll_read(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut ReadBuf<'_>) -> Poll<io::Result<()>> {
        let this = &mut *self;
        limited(Pin::new(&mut this.inner).poll_read(cx, buf), this.limit, &mut this.reading, cx)
    }
}

impl<S: AsyncWrite + Unpin> AsyncWrite for Timed<S> {
    fn poll_write(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &[u8]) -> Poll<io::Result<usize>> {
        let this = &mut *self;
        limited(Pin::new(&mut this.inner).poll_write(cx, buf), this.limit, &mut this.writing, cx)
    }
    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let this = &mut *self;
        limited(Pin::new(&mut this.inner).poll_flush(cx), this.limit, &mut this.writing, cx)
    }
    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let this = &mut *self;
        limited(Pin::new(&mut this.inner).poll_shutdown(cx), this.limit, &mut this.writing, cx)
    }
}

/// Connects within `limit`, and gives a stream whose reads and writes have it too.
///
/// # Errors
/// When the connection fails, or takes too long.
pub async fn connect(address: impl ToSocketAddrs, limit: Duration) -> io::Result<Timed<TcpStream>> {
    #[expect(clippy::disallowed_methods, reason = "the one place, inside a timeout")]
    let stream = timeout(limit, TcpStream::connect(address)).await??;
    Ok(Timed::new(stream, limit))
}

/// Waits for Ctrl-C, or for the signal that a service manager sends.
///
/// # Errors
/// When the handler cannot be installed.
pub async fn stop_requested() -> io::Result<()> {
    #[expect(clippy::disallowed_methods, reason = "the one place, with SIGTERM beside it")]
    let ctrl_c = tokio::signal::ctrl_c();
    #[cfg(unix)]
    {
        let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
        tokio::select! { asked = ctrl_c => asked, _ = term.recv() => Ok(()) }
    }
    #[cfg(windows)]
    {
        let mut close = tokio::signal::windows::ctrl_close()?;
        let mut shutdown = tokio::signal::windows::ctrl_shutdown()?;
        tokio::select! { asked = ctrl_c => asked, _ = close.recv() => Ok(()), _ = shutdown.recv() => Ok(()) }
    }
}
