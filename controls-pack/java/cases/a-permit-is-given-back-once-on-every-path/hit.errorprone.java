import controls.Permit;
import java.util.concurrent.*; import java.util.concurrent.locks.*;
final class Permits {
  private final Lock lock = new ReentrantLock(); private final Semaphore s = new Semaphore(1); private int n;
  void insideTry() throws InterruptedException { try { s.acquire(); n++; } finally { s.release(); } }                // expect: ReleaseMayNotRun RawSemaphore
  void workBetween() { lock.lock(); check(); try { n++; } finally { lock.unlock(); } }                              // expect: ReleaseMayNotRun
  void noFinally() { lock.lock(); check(); n++; lock.unlock(); }                                                    // expect: ReleaseMayNotRun
  void tryNoFinally() { if (lock.tryLock()) { check(); lock.unlock(); } }                                           // expect: ReleaseMayNotRun
  void permit(Runnable r) throws InterruptedException { s.acquire(); r.run(); s.release(); }                       // expect: ReleaseMayNotRun RawSemaphore
  void handedOn(Executor ex, Runnable r) throws InterruptedException { s.acquire(); ex.execute(() -> { try { r.run(); } finally { s.release(); } }); } // expect: ReleaseMayNotRun RawSemaphore
  void elsewhere() throws InterruptedException { s.acquire(); }                                                    // expect: RawSemaphore
  void unclosed(Runnable r) throws InterruptedException { Permit p = Permit.take(s); r.run(); p.close(); }         // expect: MustBeClosed
  void check() { if (n > 9) throw new IllegalStateException(); }
}
