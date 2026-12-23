use clap::Parser as _;
pub fn stop() {
    std::process::exit(3); //~ clippy::exit clippy::disallowed_methods
}
pub fn on_error(e: &clap::Error) {
    e.exit(); //~ clippy::disallowed_methods
}
#[must_use]
pub fn arguments(c: clap::Command) -> clap::ArgMatches {
    c.get_matches() //~ clippy::disallowed_methods
}
#[non_exhaustive]
pub struct Cli;
impl clap::FromArgMatches for Cli {
    fn from_arg_matches(_: &clap::ArgMatches) -> Result<Self, clap::Error> { Ok(Self) }
    fn update_from_arg_matches(&mut self, _: &clap::ArgMatches) -> Result<(), clap::Error> { Ok(()) }
}
impl clap::Args for Cli {
    fn augment_args(c: clap::Command) -> clap::Command { c }
    fn augment_args_for_update(c: clap::Command) -> clap::Command { c }
}
impl clap::CommandFactory for Cli {
    fn command() -> clap::Command { clap::Command::new("x") }
    fn command_for_update() -> clap::Command { clap::Command::new("x") }
}
impl clap::Parser for Cli {}
#[must_use]
pub fn parsed() -> Cli {
    Cli::parse() //~ clippy::disallowed_methods
}
