// fails-with: deoptimised after the warm-up
import controls.DeoptReport;
import controls.Ready;
import controls.WarmUp;
import java.nio.file.*;
import java.util.List;
final class Main {
  static int path(int x) { int r = x + 1; if (x < 0) r = Math.floorMod(r * 31, 97); return r; }
  static int run(int from) { int t = 0; for (int i = 0; i < 50; i++) t += path(from + i); return t; }
  public static void main(String[] a) throws Exception {
    Path file = Files.createTempFile("run", ".jfr");
    try (var recording = new jdk.jfr.Recording(jdk.jfr.Configuration.getConfiguration("default"))) {
      recording.start();
      for (int i = 0; i < 60_000; i++) WarmUp.sink(run(1)); // ordinary input alone
      Thread.sleep(300);
      Ready.mark();
      for (int i = 0; i < 100; i++) { WarmUp.sink(run(1)); WarmUp.sink(run(-50)); }
      recording.stop();
      recording.dump(file);
      List<String> found = DeoptReport.read(file, List.of(Main.class.getName()));
      if (!found.isEmpty()) throw new AssertionError("deoptimised after the warm-up: " + found);
    } finally { Files.deleteIfExists(file); }
  }
}
