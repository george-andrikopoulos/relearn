package controls;

import java.io.IOException;
import java.nio.file.Path;
import java.time.Instant;
import java.util.*;
import jdk.jfr.consumer.*;

/**
 * Reads the recording of a real run, a load test or a day in production, and names every deoptimisation on the hot path
 * after {@link Ready#mark}. {@code java controls.DeoptReport run.jfr com.example.Pricer ...} takes classes or packages.
 * Both settings that come with the JDK record these events. Exit 0: none. 1: some. 2: the recording cannot say, because it
 * has no mark or did not record deoptimisations.
 */
public final class DeoptReport {
  /** The recording has no answer. */
  public static final class CannotTell extends Exception {
    CannotTell(String why) { super(why); }
  }

  private DeoptReport() {}

  public static List<String> read(Path recording, List<String> path) throws IOException, CannotTell {
    Instant ready = null;
    boolean isRecorded = false;
    Map<Long, String> names = new HashMap<>();
    List<RecordedEvent> all = new ArrayList<>();
    try (RecordingFile file = new RecordingFile(recording)) {
      for (var type : file.readEventTypes()) names.put(type.getId(), type.getName());
      while (file.hasMoreEvents()) {
        RecordedEvent e = file.readEvent();
        switch (e.getEventType().getName()) {
          case "controls.Ready" -> ready = ready == null || e.getStartTime().isBefore(ready) ? e.getStartTime() : ready;
          case "jdk.ActiveSetting" -> isRecorded |= "jdk.Deoptimization".equals(names.get(e.getLong("id"))) && "enabled".equals(e.getString("name")) && "true".equals(e.getString("value"));
          case "jdk.Deoptimization" -> all.add(e);
          default -> { }
        }
      }
    }
    if (ready == null) throw new CannotTell("no controls.Ready event: call Ready.mark() when the warm-up is over");
    if (!isRecorded) throw new CannotTell("jdk.Deoptimization was not recorded");
    Map<String, Integer> found = new TreeMap<>();
    for (RecordedEvent e : all) {
      RecordedMethod m = e.getValue("method");
      if (m == null || e.getStartTime().isBefore(ready)) continue;
      String type = m.getType().getName();
      if (path.stream().anyMatch(p -> type.equals(p) || type.startsWith(p + ".") || type.startsWith(p + "$"))) found.merge(type + "." + m.getName() + ":" + e.getInt("lineNumber") + " " + e.getString("reason"), 1, Integer::sum);
    }
    return found.entrySet().stream().map(f -> f.getKey() + " x" + f.getValue()).toList();
  }

  public static void main(String[] args) throws IOException {
    if (args.length < 2) { System.err.println("usage: DeoptReport run.jfr CLASS-OR-PACKAGE ..."); System.exit(2); }
    try {
      List<String> found = read(Path.of(args[0]), List.of(args).subList(1, args.length));
      found.forEach(f -> System.out.println("deoptimised after the warm-up: " + f));
      System.exit(found.isEmpty() ? 0 : 1);
    } catch (CannotTell e) {
      System.err.println(e.getMessage());
      System.exit(2);
    }
  }
}
