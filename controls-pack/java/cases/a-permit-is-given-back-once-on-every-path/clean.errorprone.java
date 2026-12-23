import controls.Permit;
import java.util.concurrent.*; import java.util.concurrent.locks.*;
final class Permits {
  private final Lock lock = new ReentrantLock(); private final Semaphore s = new Semaphore(1); private int n;
  void locked() { lock.lock(); try { n++; } finally { lock.unlock(); } }
  boolean tried() { if (!lock.tryLock()) return false; try { n++; return true; } finally { lock.unlock(); } }
  void tried2() { if (lock.tryLock()) { try { n++; } finally { lock.unlock(); } } }
  void block(Runnable r) throws InterruptedException { try (Permit p = Permit.take(s)) { r.run(); } }
  void handedOn(Executor ex, Runnable r) throws InterruptedException { Permit.run(s, ex, r); }
  private final ReadWriteLock rw = new ReentrantReadWriteLock();
  void upgraded() { Lock l = rw.readLock(); try { l.lock(); if (n == 0) { l.unlock(); l = rw.writeLock(); l.lock(); n++; } } finally { l.unlock(); } }
  void timed() { try { if (!lock.tryLock(1, TimeUnit.SECONDS)) return; } catch (InterruptedException e) { Thread.currentThread().interrupt(); return; } try { n++; } finally { lock.unlock(); } }
}
