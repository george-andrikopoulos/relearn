// fails-with: Recursive update
import java.util.*; import java.util.concurrent.*;
final class Main {
  static final Map<Integer, Long> MEMO = new ConcurrentHashMap<>();
  static Long fib(int n) { return n < 2 ? (Long) (long) n : MEMO.computeIfAbsent(n, k -> fib(k - 1) + fib(k - 2)); }
  public static void main(String[] a) { if (fib(80) != 23416728348467685L) throw new AssertionError("wrong"); }
}
