import java.time.*;
final class Clocks {
  private final long started = System.currentTimeMillis();                          // expect: RawClock
  long since() { return System.currentTimeMillis() - started; }                     // expect: WallClockElapsed RawClock
  boolean late(long ms) { long end = System.currentTimeMillis() + ms; work(); return System.currentTimeMillis() > end; } // expect: WallClockElapsed RawClock
  Duration took() { Instant a = Instant.now(); work(); return Duration.between(a, Instant.now()); }                     // expect: WallClockElapsed RawClock
  boolean before(long deadline) { return System.nanoTime() < deadline; }            // expect: NanoTimeCompared RawClock
  private long last;
  void tick() { if (last == 0) last = System.nanoTime(); }                          // expect: NanoTimeCompared RawClock
  long unseen(long from) { return System.currentTimeMillis() - from; }              // expect: RawClock
  void work() { }
}
