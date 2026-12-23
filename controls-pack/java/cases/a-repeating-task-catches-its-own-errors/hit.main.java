// fails-with: stopped after 2 runs
import java.util.concurrent.*; import java.util.concurrent.atomic.*;
final class Main {
  public static void main(String[] a) throws Exception {
    AtomicInteger runs = new AtomicInteger();
    try (ScheduledExecutorService s = Executors.newSingleThreadScheduledExecutor()) {
      s.scheduleAtFixedRate(() -> { if (runs.incrementAndGet() == 2) throw new IllegalStateException(); }, 0, 5, TimeUnit.MILLISECONDS);
      Thread.sleep(500); s.shutdownNow();
    }
    if (runs.get() < 4) throw new AssertionError("stopped after " + runs + " runs");
  }
}
