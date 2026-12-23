import java.util.*; import java.util.concurrent.*; import java.util.function.*;
final class Queues {
  Queue<String> a() { return new LinkedBlockingQueue<>(); }                        // expect: UnboundedQueue
  Queue<String> b() { return new ConcurrentLinkedQueue<>(); }                      // expect: UnboundedQueue
  Deque<String> c() { return new LinkedBlockingDeque<>(List.of("x")); }            // expect: UnboundedQueue
  Supplier<Queue<String>> d() { return LinkedBlockingQueue::new; }                 // expect: UnboundedQueue
  ExecutorService e() { return Executors.newFixedThreadPool(2); }                  // expect: UnboundedQueue
}
