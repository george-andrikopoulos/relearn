fn unpack(b: &[u8]) -> io::Result<Vec<u8>> {
    let mut out = Vec::new();
    MultiGzDecoder::new(b).take(LIMIT + 1).read_to_end(&mut out)?;
    if out.len() as u64 > LIMIT { return Err(too_large()); }
    Ok(out)
}
