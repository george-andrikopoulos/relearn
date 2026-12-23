import controls.HotPath;
final class Book {
  record OrderId(long value) {}
  private long last;
  @HotPath void seen(OrderId id) { last = id.value(); }
  OrderId last() { return new OrderId(last); }
}
