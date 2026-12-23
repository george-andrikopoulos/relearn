import controls.Allocation;
final class Main {
  record OrderId(long value) {}
  static long path(int n) { long s = 0; for (int i = 0; i < n; i++) { OrderId id = new OrderId(i); s += id.value(); } return s; }
  public static void main(String[] a) { Allocation.assertNone(() -> Allocation.sink(path(1000))); }
}
