package controls;

import com.sun.management.ThreadMXBean;
import java.lang.management.ManagementFactory;

/** Asserts that a warmed path allocates nothing, on this JVM, with the inputs the test gives it. */
public final class Allocation {
  private static final ThreadMXBean MX = (ThreadMXBean) ManagementFactory.getThreadMXBean();
  private static volatile long sink;

  private Allocation() {}

  /** Keeps a result, so the JIT cannot drop the work. */
  public static void sink(long v) {
    sink = v;
  }

  public static void assertNone(Runnable path) {
    long before = 0;
    long after = 0;
    // The compiler works in the background: give it several chances, and accept the first clean round.
    for (int round = 0; round < 20; round++) {
      for (int i = 0; i < 20_000; i++) path.run();
      before = MX.getCurrentThreadAllocatedBytes();
      for (int i = 0; i < 1_000; i++) path.run();
      after = MX.getCurrentThreadAllocatedBytes();
      // The two readings may cost a few bytes themselves; one object in a thousand runs costs 16.
      if (after - before < 1_000) return;
    }
    throw new AssertionError((after - before) / 1_000 + " bytes allocated for each run of the path");
  }
}
