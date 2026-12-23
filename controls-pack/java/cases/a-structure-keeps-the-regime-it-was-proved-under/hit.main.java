// fails-with: the consumer is
import controls.jctools.MpscInbox;
final class Main {
  public static void main(String[] a) throws Exception {
    MpscInbox<String> in = new MpscInbox<>(8);
    if (!in.offer("x") || !in.offer("y")) throw new AssertionError("full");
    Thread first = new Thread(() -> in.poll(s -> { })); first.start(); first.join();
    in.poll(s -> { }); // a second consumer
  }
}
