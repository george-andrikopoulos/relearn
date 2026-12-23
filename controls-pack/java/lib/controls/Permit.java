package controls;

import com.google.errorprone.annotations.MustBeClosed;
import java.util.concurrent.CompletionStage;
import java.util.concurrent.Executor;
import java.util.concurrent.Semaphore;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.function.Supplier;

/** One taken permit. Closing it twice gives back one. The check RawSemaphore refuses a bare acquire or release. */
@SuppressWarnings("RawSemaphore") // the one place that may
public final class Permit implements AutoCloseable {
  private final Semaphore from;
  private final AtomicBoolean open = new AtomicBoolean(true);

  private Permit(Semaphore from) {
    this.from = from;
  }

  /** For one block: try (Permit p = Permit.take(s)) { .. }. */
  @MustBeClosed
  public static Permit take(Semaphore s) throws InterruptedException {
    s.acquire();
    return new Permit(s);
  }

  /** Runs work if a permit comes in time. False: it did not, and nothing ran. */
  public static boolean tryRun(Semaphore s, long wait, TimeUnit unit, Runnable work) throws InterruptedException {
    if (!s.tryAcquire(wait, unit)) return false;
    try (Permit p = new Permit(s)) {
      work.run();
      return true;
    }
  }

  /** Hands the permit to a task. It comes back when the task ends, and also when the executor refuses the task. */
  @SuppressWarnings("CatchesEverything") // Thread.start can throw an Error, and it is thrown on
  public static void run(Semaphore s, Executor on, Runnable task) throws InterruptedException {
    s.acquire();
    Permit p = new Permit(s);
    try {
      on.execute(() -> {
        try (p) {
          task.run();
        }
      });
    } catch (Throwable t) {
      p.close();
      throw t;
    }
  }

  /** Holds the permit until the returned stage ends, in whatever way. */
  @SuppressWarnings({"CatchesEverything", "FutureReturnValueIgnored"}) // attached to the source; the caller gets the source
  public static <T> CompletionStage<T> during(Semaphore s, Supplier<? extends CompletionStage<T>> work) throws InterruptedException {
    s.acquire();
    Permit p = new Permit(s);
    try {
      CompletionStage<T> stage = work.get();
      stage.whenComplete((v, e) -> p.close());
      return stage;
    } catch (Throwable t) {
      p.close();
      throw t;
    }
  }

  @Override
  public void close() {
    if (open.compareAndSet(true, false)) from.release();
  }
}
