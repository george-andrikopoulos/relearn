import controls.HotPath;
import java.util.concurrent.atomic.*;
final class Counter {
  private final AtomicLong n = new AtomicLong();
  @HotPath long loop() { long v; do { v = n.get(); } while (!n.compareAndSet(v, v + 2)); return v; }          // expect: HotPathRetries
  @HotPath long forever() { for (;;) { long v = n.get(); if (n.compareAndSet(v, v + 2)) return v; } }         // expect: HotPathRetries
  @HotPath long hidden() { return n.updateAndGet(v -> v + 2); }                                               // expect: HotPathRetries
}
