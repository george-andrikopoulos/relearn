// fails-with: share a line
import controls.*;
final class Main {
  static final class Ring { @WrittenBy("producer") volatile long head; @WrittenBy("consumer") volatile long tail; }
  public static void main(String[] a) { LineLayout.assertSeparated(Ring.class); }
}
