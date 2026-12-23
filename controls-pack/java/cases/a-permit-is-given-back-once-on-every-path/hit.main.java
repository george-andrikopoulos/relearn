// fails-with: permits left: 0
import java.util.concurrent.*;
final class Main {
  public static void main(String[] a) throws Exception {
    Semaphore s = new Semaphore(1);
    Executor refuses = r -> { throw new RejectedExecutionException(); };
    try { s.acquire(); refuses.execute(() -> { try { } finally { s.release(); } }); } catch (RejectedExecutionException e) { }
    if (s.availablePermits() != 1) throw new AssertionError("permits left: " + s.availablePermits());
  }
}
