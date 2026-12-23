use held::slot::Slot;
#[test]
fn a_handler_may_use_the_slot() {
    let list = Slot::new(vec![1]);
    let inner = list.with(|all| { all.push(2); list.with(|again| again.push(3)) });
    assert_eq!(inner, Some(None), "the inner call finds it empty and does not panic");
    assert_eq!(list.take(), Some(vec![1, 2]));
}
#[test]
fn what_is_put_in_meanwhile_wins() {
    let slot = Slot::new(1);
    slot.with(|_| slot.put(5));
    assert_eq!(slot.take(), Some(5));
}
