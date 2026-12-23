package controls.jctools;

import controls.HotPath;
import controls.PollState;
import controls.SingleOwner;
import java.util.function.Consumer;
import org.jctools.queues.MpscArrayQueue;

/** A bounded queue of many producers and one consumer thread. The bound, the regime and the window are all in the type. */
public final class MpscInbox<T> {
  private final MpscArrayQueue<T> queue;
  private final SingleOwner consumer = new SingleOwner("the consumer");

  @SuppressWarnings("RawSingleSidedQueue") // the one place that may
  public MpscInbox(int capacity) {
    queue = new MpscArrayQueue<>(capacity);
  }

  /** False: the queue is full, and the caller decides what to drop or whom to tell. */
  @com.google.errorprone.annotations.CheckReturnValue
  public boolean offer(T item) {
    return queue.offer(item);
  }

  @HotPath
  @SuppressWarnings("HotPathLeaves") // JCTools: no allocation, no lock; into.accept is the caller's
  public PollState poll(Consumer<? super T> into) {
    consumer.check();
    T item = queue.relaxedPoll();
    if (item != null) {
      into.accept(item);
      return PollState.ITEM;
    }
    // null and not empty: a producer has claimed the slot and has not filled it yet.
    return queue.isEmpty() ? PollState.EMPTY : PollState.NOT_YET;
  }
}
