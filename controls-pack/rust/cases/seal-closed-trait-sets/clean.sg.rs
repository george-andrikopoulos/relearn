mod private { pub trait Sealed {} }
pub trait UnitKind: private::Sealed { fn suffix() -> &'static str; }
/// Where rows are stored.
// open: a user brings the storage
#[diagnostic::on_unimplemented(message = "no storage")]
pub trait Storage { fn put(&mut self); }
pub(crate) trait Inside {}
