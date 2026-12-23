async fn next(stream: &mut S) {
    loop {
        tokio::select! {
            read = stream.read_exact(&mut header) => handle(read), //~ cancel-unsafe-in-select
            () = stop.cancelled() => return,
        }
    }
}
