package controls;

import java.time.Clock;
import java.time.Instant;

/** When something happened, for a log, a file or a person. It has no way to subtract another one. */
@SuppressWarnings("RawClock") // the one place that may
public record WallTime(Instant stamp) {
  public static WallTime now(Clock clock) {
    return new WallTime(clock.instant());
  }

  public static WallTime now() {
    return now(Clock.systemUTC());
  }

  @Override
  public String toString() {
    return stamp.toString();
  }
}
