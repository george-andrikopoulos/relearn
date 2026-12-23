import controls.Permit;
import java.util.concurrent.*;
final class Main {
  static final Semaphore S = new Semaphore(1);
  static void one(String after) { if (S.availablePermits() != 1) throw new AssertionError(after + ": permits left: " + S.availablePermits()); }
  public static void main(String[] a) throws Exception {
    try { Permit.run(S, r -> { throw new RejectedExecutionException(); }, () -> { }); } catch (RejectedExecutionException e) { one("refused"); }
    try { Permit.run(S, Runnable::run, () -> { throw new IllegalStateException(); }); } catch (IllegalStateException e) { one("ran in the caller and threw"); }
    Permit.run(S, Runnable::run, () -> { }); one("ran");
    CompletableFuture<Integer> f = new CompletableFuture<>();
    Permit.during(S, () -> f); f.cancel(true); one("cancelled");
    try { Permit.during(S, () -> { throw new IllegalStateException(); }); } catch (IllegalStateException e) { one("no stage"); }
    try (Permit p = Permit.take(S)) { p.close(); one("closed twice"); }
    one("block");
    if (!Permit.tryRun(S, 1, TimeUnit.SECONDS, () -> { })) throw new AssertionError("no permit");
    one("tryRun");
  }
}
