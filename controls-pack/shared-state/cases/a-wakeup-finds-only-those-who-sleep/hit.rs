//~ want: E0599
use house_types::gate::Gate;
pub fn cancel(gate: &Gate<bool>) { gate.notify_all(); }
fn main() {}
