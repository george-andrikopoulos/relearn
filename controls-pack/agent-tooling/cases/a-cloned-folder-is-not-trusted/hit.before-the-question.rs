//~ want: E0599
use agent_types::folder::Folder;
fn main() -> std::io::Result<()> {
    let folder = Folder::open(".".as_ref(), &["hooks.json"])?;
    let _hooks = folder.settings("hooks.json"); // nobody was asked
    Ok(())
}
