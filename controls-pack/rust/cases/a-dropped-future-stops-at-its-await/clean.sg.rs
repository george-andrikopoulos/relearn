async fn next(framed: &mut F) {
    loop {
        tokio::select! {
            frame = framed.next() => { out.write_all(&frame).await?; }
            () = stop.cancelled() => return,
        }
    }
}
