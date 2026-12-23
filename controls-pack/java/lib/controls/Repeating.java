package controls;

import java.time.Duration;
import java.util.concurrent.ScheduledExecutorService;
import java.util.concurrent.ScheduledFuture;
import java.util.concurrent.TimeUnit;
import java.util.function.Consumer;

/** A repeating task that outlives its own failures. The check RawSchedule refuses the bare methods. */
@SuppressWarnings("RawSchedule") // the one place that may
public final class Repeating {
  private Repeating() {}

  /** At a fixed rate. Each failure is logged, and then onFailure is told. */
  public static ScheduledFuture<?> every(ScheduledExecutorService on, Duration period, Runnable task, Consumer<Throwable> onFailure) {
    return on.scheduleAtFixedRate(guarded(task, onFailure), 0, period.toNanos(), TimeUnit.NANOSECONDS);
  }

  /** With a fixed pause between the end of one run and the start of the next. */
  public static ScheduledFuture<?> after(ScheduledExecutorService on, Duration pause, Runnable task, Consumer<Throwable> onFailure) {
    return on.scheduleWithFixedDelay(guarded(task, onFailure), 0, pause.toNanos(), TimeUnit.NANOSECONDS);
  }

  @SuppressWarnings("CatchesEverything") // the outer edge of a thread: whatever leaves here ends the schedule
  private static Runnable guarded(Runnable task, Consumer<Throwable> onFailure) {
    return () -> {
      try {
        task.run();
      } catch (Throwable t) {
        System.getLogger(Repeating.class.getName()).log(System.Logger.Level.ERROR, "a repeating task failed, and runs again at its next turn", t);
        try {
          onFailure.accept(t);
        } catch (Throwable second) {
          System.getLogger(Repeating.class.getName()).log(System.Logger.Level.ERROR, "the failure handler of a repeating task failed", second);
        }
      }
    };
  }
}
