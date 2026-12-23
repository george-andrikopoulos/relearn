import java.util.*; import java.util.concurrent.*;
final class Queues {
  Queue<String> a() { return new LinkedBlockingQueue<>(1024); }
  Queue<String> b() { return new ArrayBlockingQueue<>(1024); }
  ExecutorService e() { return new ThreadPoolExecutor(2, 2, 0, TimeUnit.SECONDS, new ArrayBlockingQueue<>(64), new ThreadPoolExecutor.AbortPolicy()); }
  @SuppressWarnings("UnboundedQueue") // the bound is the number of open orders, which Permit holds
  Queue<String> stated() { return new ConcurrentLinkedQueue<>(); }
}
