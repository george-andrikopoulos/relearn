// fails-with: built without its constructor
import java.io.*;
final class Main {
  static final class Range implements Serializable { private static final long serialVersionUID = 1; int lo, hi; Range(int lo, int hi) { if (lo > hi) throw new IllegalArgumentException(); this.lo = lo; this.hi = hi; } }
  public static void main(String[] a) throws Exception {
    Range r = new Range(1, 2); r.lo = 9; // stands for a changed byte stream
    var out = new ByteArrayOutputStream(); try (var o = new ObjectOutputStream(out)) { o.writeObject(r); }
    try (var in = new ObjectInputStream(new ByteArrayInputStream(out.toByteArray()))) { Range x = (Range) in.readObject(); if (x.lo > x.hi) throw new AssertionError("built without its constructor: " + x.lo + " > " + x.hi); }
  }
}
