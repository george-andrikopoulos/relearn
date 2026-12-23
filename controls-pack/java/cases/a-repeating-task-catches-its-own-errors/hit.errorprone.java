import java.util.*; import java.util.concurrent.*;
final class Push {
  void rate(ScheduledExecutorService s, Runnable r) { var f = s.scheduleAtFixedRate(r, 0, 1, TimeUnit.SECONDS); keep(f); } // expect: RawSchedule
  void delay(ScheduledThreadPoolExecutor s, Runnable r) { var f = s.scheduleWithFixedDelay(r, 0, 1, TimeUnit.SECONDS); keep(f); } // expect: RawSchedule
  void timer(Timer u, TimerTask t) { u.schedule(t, 0, 1000); }                                                            // expect: RawSchedule
  Timer make() { return new Timer("t"); }                                                                                 // expect: RawSchedule
  void lost(ScheduledExecutorService s, Runnable r) { s.scheduleAtFixedRate(r, 0, 1, TimeUnit.SECONDS); }                 // expect: RawSchedule FutureReturnValueIgnored
  void keep(Future<?> f) { }
}
