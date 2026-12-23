import controls.HotPath;
import java.io.*; import java.util.concurrent.locks.*;
final class Send {
  private final Lock lock = new ReentrantLock(); private int n;
  @HotPath void write(OutputStream o) throws IOException { o.write(1); }           // expect: HotPathLeaves
  @HotPath void say() { System.out.println("sent"); }                              // expect: HotPathLeaves
  @HotPath void stamp(long[] at) { at[0] = java.time.Instant.now().toEpochMilli(); } // expect: HotPathLeaves
  @HotPath void locked() { lock.lock(); try { n++; } finally { lock.unlock(); } }  // expect: HotPathLeaves
  @HotPath synchronized int count() { return n; }                                  // expect: HotPathLeaves
}
