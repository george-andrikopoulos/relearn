package controls;

import java.time.Duration;
import java.util.List;
import java.util.concurrent.CopyOnWriteArrayList;
import jdk.jfr.consumer.RecordedEvent;
import jdk.jfr.consumer.RecordingStream;

/** Asserts that the warm-up has shown the compiler every kind of input the path will meet. */
public final class WarmUp {
  private static volatile long sink;

  private WarmUp() {}

  /** Keeps a result, so the JIT cannot drop the work. */
  public static void sink(long v) {
    sink = v;
  }

  /** Call it after the warm-up, with the unusual inputs. Counts only frames of the package or class of path. */
  public static void assertNoDeoptimisation(Class<?> path, Runnable unusual) {
    List<String> seen = new CopyOnWriteArrayList<>();
    try (RecordingStream rs = new RecordingStream()) {
      rs.enable("jdk.Deoptimization").withStackTrace();
      rs.onEvent("jdk.Deoptimization", e -> { if (in(path, e)) seen.add(e.getStackTrace().getFrames().get(0).getMethod().getName() + " " + e.getString("reason")); });
      rs.startAsync();
      pause(Duration.ofMillis(300)); // let the background compiler finish the warm-up
      seen.clear();
      unusual.run();
      rs.stop(); // flushes what was recorded
    }
    if (!seen.isEmpty()) throw new AssertionError("deoptimised: " + seen);
  }

  private static boolean in(Class<?> path, RecordedEvent e) {
    return e.getStackTrace() != null && !e.getStackTrace().getFrames().isEmpty()
        && e.getStackTrace().getFrames().get(0).getMethod().getType().getName().startsWith(path.getName());
  }

  private static void pause(Duration d) {
    try {
      Thread.sleep(d);
    } catch (InterruptedException e) {
      Thread.currentThread().interrupt();
    }
  }
}
