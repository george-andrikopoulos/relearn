import controls.Repeating;
import java.time.Duration; import java.util.concurrent.*;
final class Push {
  Future<?> every(ScheduledExecutorService s, Runnable r) { return Repeating.every(s, Duration.ofSeconds(1), r, t -> System.err.println("push failed " + t)); }
  Future<?> once(ScheduledExecutorService s, Runnable r) { return s.schedule(r, 1, TimeUnit.SECONDS); }
}
