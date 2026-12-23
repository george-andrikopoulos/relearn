import controls.HotPath;
final class Book {
  record OrderId(long value) {}
  private OrderId last = new OrderId(0);
  @HotPath void seen(long id) { last = new OrderId(id); }                          // expect: HotPathAllocates
  long last() { return last.value(); }
}
