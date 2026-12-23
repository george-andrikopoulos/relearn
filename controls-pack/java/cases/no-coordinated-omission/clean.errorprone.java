import controls.OpenLoop;
import java.time.Duration;
import org.HdrHistogram.Histogram;
final class Load {
  OpenLoop.Result open(Runnable request) { return OpenLoop.run(1000, Duration.ofSeconds(1), request); }
  void corrected(Histogram h, long took) { h.recordValueWithExpectedInterval(took, 1_000_000); }
}
