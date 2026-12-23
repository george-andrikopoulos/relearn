import controls.*; import controls.jctools.MpscInbox;
import java.util.concurrent.*; import java.util.concurrent.atomic.*;
final class Main {
  public static void main(String[] a) throws Exception {
    MpscInbox<Integer> in = new MpscInbox<>(1024);
    int each = 200_000; AtomicLong sum = new AtomicLong(); long[] seen = new long[1];
    try (ExecutorService ex = Executors.newFixedThreadPool(4)) {
      for (int p = 0; p < 4; p++) ex.execute(() -> { for (int i = 1; i <= each; i++) { while (!in.offer(i)) Thread.onSpinWait(); } });
      while (seen[0] < 4L * each) {
        switch (in.poll(i -> { sum.addAndGet(i); seen[0]++; })) { case ITEM -> { } case NOT_YET -> Thread.onSpinWait(); case EMPTY -> Thread.yield(); }
      }
    }
    if (sum.get() != 4L * each * (each + 1L) / 2) throw new AssertionError("lost or repeated: " + sum);
    if (in.poll(i -> { }) != PollState.EMPTY) throw new AssertionError("not drained");
  }
}
