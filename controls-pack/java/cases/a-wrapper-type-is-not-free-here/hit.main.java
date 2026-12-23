// fails-with: bytes allocated
import controls.Allocation;
final class Main {
  record OrderId(long value) {}
  static OrderId last = new OrderId(0);
  static long path(int n) { long s = 0; for (int i = 0; i < n; i++) { last = new OrderId(i); s += last.value(); } return s; }
  public static void main(String[] a) { Allocation.assertNone(() -> Allocation.sink(path(1000))); }
}
