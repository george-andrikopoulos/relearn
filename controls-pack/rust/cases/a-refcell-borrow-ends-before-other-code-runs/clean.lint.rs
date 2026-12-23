use held::slot::Slot;
pub struct Handlers(Slot<Vec<fn()>>);
impl Handlers {
    pub fn run(&self) {
        let ran: Option<()> = self.0.with(|all| all.iter().for_each(|f| f()));
        assert!(ran.is_some(), "run inside run");
    }
}
