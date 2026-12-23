package controls;

import java.lang.invoke.MethodHandles;
import java.lang.invoke.VarHandle;
import org.jspecify.annotations.Nullable;

/**
 * Holds a structure to the one thread its proof assumed. The first caller becomes the owner; any other thread fails with a
 * message, where the structure itself would lose or repeat an item without one.
 */
public final class SingleOwner {
  private static final VarHandle OWNER;

  static {
    try {
      OWNER = MethodHandles.lookup().findVarHandle(SingleOwner.class, "owner", Thread.class);
    } catch (ReflectiveOperationException e) {
      throw new ExceptionInInitializerError(e);
    }
  }

  private final String role;
  private volatile @Nullable Thread owner;

  public SingleOwner(String role) {
    this.role = role;
  }

  @HotPath
  public void check() {
    Thread me = Thread.currentThread();
    if (owner != me && !OWNER.compareAndSet(this, (Thread) null, me)) throw new IllegalStateException(role + " is " + owner + ", and " + me + " called");
  }
}
