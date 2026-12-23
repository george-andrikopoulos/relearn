import com.google.errorprone.annotations.*; import com.google.errorprone.annotations.concurrent.GuardedBy; import org.jspecify.annotations.Nullable;
final class Publish {
  private @Nullable Object inst; private volatile int vol;
  @Nullable Object get() { if (inst == null) { synchronized (this) { if (inst == null) inst = new Object(); } } return inst; } // expect: DoubleCheckedLocking
  void hit() { vol++; }                                                            // expect: NonAtomicVolatileUpdate
  @GuardedBy("this") private int g; int peek() { return g; }                       // expect: GuardedBy
  @Immutable static final class Im { int x; }                                      // expect: Immutable
}
