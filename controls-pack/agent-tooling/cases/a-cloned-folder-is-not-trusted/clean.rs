use agent_types::folder::{Approvals, Folder};
fn main() -> std::io::Result<()> {
    let mut kept = Approvals::default();
    let trusted = match Folder::open(".".as_ref(), &["Cargo.toml", "hooks.json"])?.check(&kept) {
        Ok(trusted) => trusted,            // nothing here can run code, or the user said yes to this content before
        Err(question) => question.yes(&mut kept), // here the user was asked
    };
    assert!(trusted.settings("not-listed").is_err());
    Ok(())
}
