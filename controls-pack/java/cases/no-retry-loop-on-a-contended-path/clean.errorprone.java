import controls.HotPath;
import java.util.concurrent.atomic.*;
final class Counter {
  private final AtomicLong n = new AtomicLong();
  @HotPath long once() { return n.getAndAdd(2); }
  @HotPath boolean one(long seen) { return n.compareAndSet(seen, seen + 2); }
  @HotPath boolean bounded(long add) { for (int i = 0; i < 4; i++) { long v = n.get(); if (n.compareAndSet(v, v + add)) return true; } return false; }
}
