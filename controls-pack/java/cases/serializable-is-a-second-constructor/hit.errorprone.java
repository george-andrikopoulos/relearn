import java.io.*; import java.util.*;
final class Serial {
  static final class Range implements Serializable { private final int lo, hi; Range(int lo, int hi) { if (lo > hi) throw new IllegalArgumentException(); this.lo = lo; this.hi = hi; } int size() { return hi - lo; } } // expect: SerializableClass
  static final class Names extends ArrayList<String> { }                           // expect: SerializableClass
  interface Event extends Serializable { }                                         // expect: SerializableClass
  static Object read(InputStream in) throws IOException, ClassNotFoundException { try (ObjectInputStream s = new ObjectInputStream(in)) { return s.readObject(); } } // expect: BanSerializableRead
}
