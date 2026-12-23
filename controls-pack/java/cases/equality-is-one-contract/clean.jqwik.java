import controls.EqualityLaws;
import java.util.*; import net.jqwik.api.*;
class KeyTest implements EqualityLaws<KeyTest.Key> {
  record Key(String venue, long id) implements Comparable<Key> { public int compareTo(Key o) { return Comparator.comparing(Key::venue).thenComparingLong(Key::id).compare(this, o); } }
  public Arbitrary<Key> values() { return Combinators.combine(Arbitraries.of("X", "Y"), Arbitraries.longs().between(0, 3)).as(Key::new); }
}
