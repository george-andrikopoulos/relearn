fn unpack(b: &[u8]) -> io::Result<Vec<u8>> {
    let mut out = Vec::new();
    MultiGzDecoder::new(b).read_to_end(&mut out)?;
    Ok(out)
}
