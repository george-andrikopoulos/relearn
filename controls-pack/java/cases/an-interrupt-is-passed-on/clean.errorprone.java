import java.util.concurrent.*;
final class Interrupts {
  private final BlockingQueue<String> q = new ArrayBlockingQueue<>(9);
  String declared() throws InterruptedException { return q.take(); }
  String restored() { try { return q.take(); } catch (InterruptedException e) { Thread.currentThread().interrupt(); return ""; } }
  void leaves() { while (true) { try { work(q.take()); } catch (InterruptedException e) { Thread.currentThread().interrupt(); return; } } }
  String after() {
    boolean interrupted = false;
    try {
      while (true) { try { return q.take(); } catch (InterruptedException e) { interrupted = true; } }
    } finally { if (interrupted) Thread.currentThread().interrupt(); }
  }
  void told(CompletableFuture<String> f) { try { f.complete(q.take()); } catch (InterruptedException e) { f.completeExceptionally(e); } }
  void named() { Thread self = Thread.currentThread(); try { q.take(); } catch (InterruptedException e) { self.interrupt(); } }
  void work(String s) { }
}
