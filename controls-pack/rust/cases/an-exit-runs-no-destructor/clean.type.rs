use held::output::Exit;
pub fn arguments(c: clap::Command) -> (Option<clap::ArgMatches>, Exit) {
    match c.try_get_matches() {
        Ok(found) => (Some(found), Exit::Done),
        Err(_help_or_usage) => (None, Exit::Usage),
    }
}
