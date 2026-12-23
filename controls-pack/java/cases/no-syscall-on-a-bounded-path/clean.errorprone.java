import controls.HotPath;
import java.lang.invoke.*;
final class Send {
  private static final VarHandle SLOT = MethodHandles.arrayElementVarHandle(long[].class); private final long[] ring = new long[8];
  @HotPath void publish(int i, long v) { SLOT.setRelease(ring, i & 7, v); }
  @HotPath long read(int i) { return (long) SLOT.getAcquire(ring, i & 7); }
}
