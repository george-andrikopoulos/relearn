import org.jctools.queues.*;
final class Feed {
  MessagePassingQueue<String> a() { return new MpscArrayQueue<>(8); }              // expect: RawSingleSidedQueue
  MessagePassingQueue<String> b() { return new SpscArrayQueue<>(8); }              // expect: RawSingleSidedQueue
}
