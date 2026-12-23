fn read(s: &str) -> Result<u16, NumberError> {
    let ip: IpAddr = s.parse()?;
    let wide = s.parse::<i64>()?;
    parse_in(s, &(1..=65535))
}
