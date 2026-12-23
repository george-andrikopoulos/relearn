// fails-with: deoptimised
import controls.WarmUp;
final class Main {
  interface Side { int price(int x); }
  record Buy(int fee) implements Side { public int price(int x) { return x + fee; } }
  record Sell(int fee) implements Side { public int price(int x) { return x * 3 - fee; } }
  static int path(Side s, int x) { int r = s.price(x); if (x < 0) r ^= 0x55; return r; }
  static int run(Side s, int from) { int t = 0; for (int i = 0; i < 50; i++) t += path(s, from + i); return t; }
  public static void main(String[] a) {
    // Warmed with ordinary input alone.
    for (int i = 0; i < 40_000; i++) WarmUp.sink(run(new Buy(1), 1));
    WarmUp.assertNoDeoptimisation(Main.class, () -> { for (int i = 0; i < 50; i++) { WarmUp.sink(run(new Buy(1), -50)); WarmUp.sink(run(new Sell(1), 1)); } });
  }
}
