import com.google.errorprone.annotations.*; import com.google.errorprone.annotations.concurrent.GuardedBy; import org.jspecify.annotations.Nullable;
import java.util.concurrent.atomic.*;
final class Publish {
  private volatile @Nullable Object inst; private final AtomicInteger hits = new AtomicInteger();
  Object get() { Object o = inst; if (o == null) { synchronized (this) { o = inst; if (o == null) { o = new Object(); inst = o; } } } return o; }
  int hit() { return hits.getAndIncrement(); }
  @GuardedBy("this") private int g; synchronized int peek() { return g; }
  @Immutable static final class Im { final int x = 1; }
}
