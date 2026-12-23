fn read(s: &str) -> Result<u16, E> {
    let port: u16 = s.parse()?; //~ narrow-parse
    let mask = s.parse::<u8>().map_err(E::NotANumber)?; //~ narrow-parse
    u16::from_str(s) //~ narrow-parse
}
