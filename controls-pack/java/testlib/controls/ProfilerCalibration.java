package controls;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashMap;
import java.util.Map;
import jdk.jfr.Recording;
import jdk.jfr.consumer.RecordedEvent;
import jdk.jfr.consumer.RecordingFile;

/**
 * Shows a profiler a thread that spends its time in one counted loop, and asks what it saw. A profiler that does not name
 * the loop here will not name one in the service either. Run it with the flags of production.
 */
public final class ProfilerCalibration {
  /** Watches the thread for about two seconds and returns the method it saw most. */
  @FunctionalInterface
  public interface Profiler {
    String busiest(Thread t) throws IOException, InterruptedException;
  }

  private static final int[] DATA = new int[1 << 24];
  private static volatile long sink;
  private static volatile boolean stop;

  private ProfilerCalibration() {}

  private static long countedLoop() {
    long s = 0;
    for (int r = 0; r < 2; r++) for (int i = 0; i < DATA.length; i++) s += DATA[i] * 31L ^ s;
    return s;
  }

  private static void innocentCaller() {
    while (!stop) sink += countedLoop();
  }

  public static void check(Profiler p) throws IOException, InterruptedException {
    stop = false;
    Thread t = new Thread(ProfilerCalibration::innocentCaller, "calibration");
    t.setDaemon(true);
    t.start();
    Thread.sleep(1500); // compiled by now
    String seen;
    try {
      seen = p.busiest(t);
    } finally {
      stop = true;
      t.join();
    }
    if (!seen.equals("countedLoop")) throw new AssertionError("the profiler named " + seen + ", and the time went to countedLoop");
  }

  public static String byStackTrace(Thread t) throws InterruptedException {
    Map<String, Integer> n = new HashMap<>();
    for (int i = 0; i < 40; i++) {
      Thread.sleep(20);
      StackTraceElement[] s = t.getStackTrace();
      if (s.length > 0) n.merge(s[0].getMethodName(), 1, Integer::sum);
    }
    return most(n);
  }

  public static String byJfr(Thread t) throws IOException, InterruptedException {
    Path f = Files.createTempFile("calibration", ".jfr");
    try (Recording r = new Recording()) {
      r.enable("jdk.ExecutionSample").with("period", "10 ms");
      r.start();
      Thread.sleep(2000);
      r.stop();
      r.dump(f);
      Map<String, Integer> n = new HashMap<>();
      for (RecordedEvent e : RecordingFile.readAllEvents(f)) {
        if (e.getEventType().getName().equals("jdk.ExecutionSample") && e.getThread("sampledThread") != null && t.getName().equals(e.getThread("sampledThread").getJavaName()) && e.getStackTrace() != null) n.merge(e.getStackTrace().getFrames().get(0).getMethod().getName(), 1, Integer::sum);
      }
      return most(n);
    } finally {
      Files.deleteIfExists(f);
    }
  }

  private static String most(Map<String, Integer> n) {
    return n.entrySet().stream().max(Map.Entry.comparingByValue()).map(Map.Entry::getKey).orElse("nothing");
  }
}
