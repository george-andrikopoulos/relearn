import controls.*;
import java.time.*;
final class Clocks {
  Duration took() { Stopwatch w = Stopwatch.start(); work(); return w.elapsed(); }
  boolean late(Duration d) { Deadline end = Deadline.in(d); work(); return end.passed(); }
  String stamp() { return WallTime.now().toString(); }
  @SuppressWarnings("RawClock") // shows that the two pattern checks accept a subtraction
  boolean right(long deadline) { return System.nanoTime() - deadline >= 0; }
  @SuppressWarnings("RawClock") // and the age of a stored date, which only the wall clock can give
  long age(java.io.File f) { return System.currentTimeMillis() - f.lastModified(); }
  void work() { }
}
