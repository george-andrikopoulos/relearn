import controls.*;
final class Main {
  static class Pad0 { long a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, aa, ab, ac, ad, ae, af; }
  static class Head extends Pad0 { @WrittenBy("producer") volatile long head; }
  static class Pad1 extends Head { long b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, ba, bb, bc, bd, be, bf; }
  static class Tail extends Pad1 { @WrittenBy("consumer") volatile long tail; }
  static final class Ring extends Tail { long c0, c1, c2, c3, c4, c5, c6, c7, c8, c9, ca, cb, cc, cd, ce, cf; }
  public static void main(String[] a) { LineLayout.assertSeparated(Ring.class); }
}
