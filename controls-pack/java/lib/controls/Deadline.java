package controls;

import java.time.Duration;

/** A point in time of this process. The reading is private, so nobody can compare it with a less-than. */
@SuppressWarnings("RawClock") // the one place that may
public final class Deadline {
  private final long at;

  private Deadline(long at) {
    this.at = at;
  }

  public static Deadline in(Duration wait) {
    return new Deadline(System.nanoTime() + wait.toNanos());
  }

  public boolean passed() {
    return System.nanoTime() - at >= 0;
  }

  /** Never below zero, so it can go straight into a timed wait. */
  public Duration left() {
    return Duration.ofNanos(Math.max(0, at - System.nanoTime()));
  }
}
