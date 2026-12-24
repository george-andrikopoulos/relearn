import controls.OnceMap;
import java.util.*; import java.util.concurrent.*;
final class Memo {
  private final Map<Integer, Long> m = new ConcurrentHashMap<>();
  private final Map<Integer, List<Integer>> lists = new ConcurrentHashMap<>();
  private final OnceMap<Integer, Long> once = new OnceMap<>();
  Long fib(int n) {
    if (n < 2) return (long) n;
    Long known = m.get(n);
    if (known != null) return known;
    long v = fib(n - 1) + fib(n - 2);
    m.putIfAbsent(n, v);
    return v;
  }
  Long fibOnce(int n) { return n < 2 ? (Long) (long) n : once.get(n, k -> fibOnce(k - 1) + fibOnce(k - 2)); }
  void count(int k) { m.merge(k, 1L, Long::sum); }
  void add(int k, int v) { lists.computeIfAbsent(k, x -> new ArrayList<>()).add(v); }
  long given(int n, java.util.function.LongSupplier made) {
    Long known = m.get(n);
    if (known != null) return known;
    long v = made.getAsLong();
    Long first = m.putIfAbsent(n, v);
    return first != null ? first : v;
  }
}
