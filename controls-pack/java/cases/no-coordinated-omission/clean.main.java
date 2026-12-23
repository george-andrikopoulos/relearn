import controls.OpenLoop;
import java.time.Duration;
final class Main {
  static int n;
  static void request() { if (++n == 50) try { Thread.sleep(400); } catch (InterruptedException e) { throw new IllegalStateException(e); } }
  public static void main(String[] a) {
    OpenLoop.Result r = OpenLoop.run(200, Duration.ofSeconds(1), Main::request);
    if (r.latency().getValueAtPercentile(90) < 100_000_000) throw new AssertionError("the stall is missing: p90 is " + r.latency().getValueAtPercentile(90) / 1000 + " us");
    if (r.latency().getTotalCount() != r.requests()) throw new AssertionError("samples left out");
  }
}
