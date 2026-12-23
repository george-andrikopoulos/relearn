import controls.HotPath;
import java.util.*; import java.util.function.*;
final class Hot {
  private int total; private String text = "";
  @HotPath byte[] owned(int n) { return new byte[n]; }                             // expect: HotPathAllocates
  @HotPath Object box(long x) { Long l = x; return l; }                            // expect: HotPathAllocates
  @HotPath IntSupplier lambda(int x) { return () -> x; }                           // expect: HotPathAllocates
  @HotPath int all(List<Integer> l) { int s = 0; for (int x : l) s += x; return s; } // expect: HotPathAllocates
  @HotPath void log(int x) { text = "x" + x; }                                     // expect: HotPathAllocates
  @HotPath int spread(int x) { return sum(x, x); }                                 // expect: HotPathAllocates
  @HotPath static int sum(int... x) { return x.length; }
  @HotPath void hidden(List<String> l) { l.add("x"); }                             // expect: HotPathLeaves
  @HotPath void cold() { grow(); }                                                 // expect: HotPathLeaves
  void grow() { total = new int[9].length; }
  int total() { return total + text.length(); }
}
