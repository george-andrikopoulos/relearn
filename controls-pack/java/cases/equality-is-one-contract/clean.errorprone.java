import java.math.BigDecimal; import java.util.*; import org.jspecify.annotations.Nullable;
final class Equality {
  record Key(String venue, long id) {}
  record Legs(List<String> legs) { Legs { legs = List.copyOf(legs); } }
  static final class Fixed { private final int v; private int hash; Fixed(int v) { this.v = v; } @Override public boolean equals(@Nullable Object o) { return o instanceof Fixed f && f.v == v; } @Override public int hashCode() { if (hash == 0) hash = v * 31; return hash; } }
  boolean money(BigDecimal a, BigDecimal b) { return a.compareTo(b) == 0; }
}
