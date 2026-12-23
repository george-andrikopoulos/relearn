import controls.OnceMap;
import java.util.concurrent.*; import java.util.concurrent.atomic.*;
final class Main {
  static final OnceMap<Integer, Long> MEMO = new OnceMap<>();
  static Long fib(int n) { return n < 2 ? (Long) (long) n : MEMO.get(n, k -> fib(k - 1) + fib(k - 2)); }
  public static void main(String[] a) throws Exception {
    check(fib(80) == 23416728348467685L, "fib");
    // The same key inside its own load fails at once, and a failed load is not kept.
    OnceMap<Integer, Integer> self = new OnceMap<>();
    boolean failed = false;
    try { self.get(1, k -> self.get(1, j -> 2)); } catch (IllegalStateException expected) { failed = true; }
    check(failed, "no failure for a load that asks for itself");
    check(self.get(1, k -> 7) == 7, "a failed load was kept");
    // Sixteen threads, one load.
    AtomicInteger loads = new AtomicInteger();
    OnceMap<String, Integer> one = new OnceMap<>();
    try (ExecutorService ex = Executors.newFixedThreadPool(16)) {
      for (int i = 0; i < 16; i++) ex.execute(() -> one.get("k", k -> { try { Thread.sleep(50); } catch (InterruptedException e) { throw new IllegalStateException(e); } return loads.incrementAndGet(); }));
    }
    check(loads.get() == 1, "loaded " + loads);
  }
  static void check(boolean ok, String what) { if (!ok) throw new AssertionError(what); }
}
