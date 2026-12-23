fn check(state: &State, given: &[u8]) -> bool { state.secret_key.as_bytes().ct_eq(given).into() }
fn is_set(o: &Option<String>) -> bool { o.is_some() }
