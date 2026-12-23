package controls;

import java.time.Duration;

/** Elapsed time. The reading is private, so nobody can compare or store it. */
@SuppressWarnings("RawClock") // the one place that may
public final class Stopwatch {
  private final long start = System.nanoTime();

  private Stopwatch() {}

  public static Stopwatch start() {
    return new Stopwatch();
  }

  public Duration elapsed() {
    return Duration.ofNanos(System.nanoTime() - start);
  }

  public long elapsedNanos() {
    return System.nanoTime() - start;
  }
}
