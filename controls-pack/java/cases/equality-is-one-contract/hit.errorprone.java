import java.math.BigDecimal; import java.util.*; import org.jspecify.annotations.Nullable;
final class Equality {
  static final class NoHash { private final int v; NoHash(int v) { this.v = v; } @Override public boolean equals(@Nullable Object o) { return o instanceof NoHash n && n.v == v; } } // expect: EqualsHashCode
  static final class Setter { private int v; void set(int v) { this.v = v; } @Override public boolean equals(@Nullable Object o) { return o instanceof Setter m && m.v == v; } @Override public int hashCode() { return v; } } // expect: MutableKey
  static final class Growing { private final List<String> l = new ArrayList<>(); void add(String s) { l.add(s); } @Override public boolean equals(@Nullable Object o) { return o instanceof Growing g && g.l.equals(l); } @Override public int hashCode() { return key(); } private int key() { return l.hashCode(); } } // expect: MutableKey
  record Bytes(byte[] b) {}                                                       // expect: ArrayRecordComponent
  record Legs(List<String> legs) {}                                               // expect: MutableKey
  boolean money(BigDecimal a, BigDecimal b) { return a.equals(b); }               // expect: BigDecimalEquals
}
