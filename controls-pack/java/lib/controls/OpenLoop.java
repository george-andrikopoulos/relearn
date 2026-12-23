package controls;

import java.time.Duration;
import java.util.concurrent.locks.LockSupport;
import org.HdrHistogram.Histogram;

/**
 * Sends requests at a stated rate and measures each from the moment it was due, so a stall is charged for every request it
 * delayed. The rate travels with the result.
 */
@SuppressWarnings({"RawClock", "RawHistogram"}) // the one place that may
public final class OpenLoop {
  /** Latencies in nanoseconds, with the rate they were taken at. */
  public record Result(double perSecond, long requests, Histogram latency) {
    public Result {
      latency = latency.copy();
    }
  }

  private OpenLoop() {}

  /** One caller, one request in flight: what the system delays is counted, and requests are not sent in parallel. */
  public static Result run(double perSecond, Duration length, Runnable request) {
    long gap = (long) (1e9 / perSecond);
    long n = length.toNanos() / gap;
    Histogram h = new Histogram(3);
    long start = System.nanoTime();
    for (long i = 0; i < n; i++) {
      long due = start + i * gap;
      for (long wait = due - System.nanoTime(); wait > 0; wait = due - System.nanoTime()) {
        if (wait > 2_000_000) LockSupport.parkNanos(wait - 1_000_000);
        else Thread.onSpinWait();
      }
      request.run();
      h.recordValue(System.nanoTime() - due);
    }
    return new Result(perSecond, n, h);
  }
}
