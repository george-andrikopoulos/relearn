import controls.Repeating;
import java.time.Duration; import java.util.concurrent.*; import java.util.concurrent.atomic.*;
final class Main {
  public static void main(String[] a) throws Exception {
    AtomicInteger runs = new AtomicInteger(), told = new AtomicInteger();
    try (ScheduledExecutorService s = Executors.newSingleThreadScheduledExecutor()) {
      Repeating.every(s, Duration.ofMillis(5), () -> { if (runs.incrementAndGet() == 2) throw new StackOverflowError(); }, t -> { told.incrementAndGet(); throw new IllegalStateException("the handler fails too"); });
      Thread.sleep(500); s.shutdownNow();
    }
    if (runs.get() < 4 || told.get() != 1) throw new AssertionError("stopped after " + runs + " runs, told " + told);
  }
}
