use house_types::setting::{Change, Credential, SettingError};
fn main() -> Result<(), SettingError> {
    let mail = Credential::unset("mail.example").change("mail.example", Change::from_form(Some("not-a-real-one"))?)?;
    assert!(mail.view().is_set());
    assert!(Change::from_form(Some("****")).is_err());
    assert_eq!(mail.change("other.example", Change::Keep).err(), Some(SettingError::AskAgain));
    Ok(())
}
