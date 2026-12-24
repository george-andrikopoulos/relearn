import java.util.*; import java.util.concurrent.*;
final class Memo {
  private final Map<Integer, Long> m = new ConcurrentHashMap<>();
  long direct(int n) { return m.computeIfAbsent(n, k -> { m.put(k + 1, 0L); return 1L; }); }               // expect: MapFunctionTouchesMap
  Long fib(int n) { return n < 2 ? (Long) (long) n : m.computeIfAbsent(n, k -> fib(k - 1) + fib(k - 2)); } // expect: MapFunctionTouchesMap
  Long load(int n) { return m.computeIfAbsent(n, this::slow); }                                             // expect: MapFunctionTouchesMap
  private Long slow(int n) { drop(n - 1); return 1L; }
  private void drop(int n) { m.remove(n); }
  long given(int n, java.util.function.LongSupplier made) { return m.computeIfAbsent(n, k -> made.getAsLong()); } // expect: MapFunctionRunsForeignCode
}
