import controls.HotPath;
import java.nio.ByteBuffer; import java.util.concurrent.atomic.AtomicLong; import java.util.function.IntSupplier;
final class Hot {
  private static final IntSupplier SEVEN = () -> 7; private final AtomicLong next = new AtomicLong();
  record Tick(long price, int size) {}
  @HotPath int encode(Tick t, ByteBuffer out) { if (out.remaining() < 12) throw new IllegalArgumentException("short buffer"); out.putLong(t.price()).putInt(clamp(t.size())); return 12; }
  @HotPath static int clamp(int x) { return Math.min(x, 1000); }
  @HotPath long id() { return next.getAndIncrement(); }
  @HotPath IntSupplier constant() { return SEVEN; }
  @HotPath long sum(long[] a) { long s = 0; for (long x : a) s += x; return s; }
}
