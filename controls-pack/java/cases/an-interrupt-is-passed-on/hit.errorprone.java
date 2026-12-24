import java.util.concurrent.*;
final class Interrupts {
  private final BlockingQueue<String> q = new ArrayBlockingQueue<>(9);
  String narrow() { try { return q.take(); } catch (InterruptedException e) { return ""; } }   // expect: InterruptForgotten
  String wide() { try { return q.take(); } catch (Exception e) { return ""; } }                // expect: InterruptedExceptionSwallowed
  void spins() { while (true) { try { work(q.take()); } catch (InterruptedException e) { Thread.currentThread().interrupt(); } } } // expect: InterruptSpins
  Runnable task() { return () -> { try { q.take(); } catch (InterruptedException e) { work("x"); } }; } // expect: InterruptForgotten
  void another(Thread helper) { try { q.take(); } catch (InterruptedException e) { helper.interrupt(); } } // expect: InterruptForgotten
  void work(String s) { }
}
