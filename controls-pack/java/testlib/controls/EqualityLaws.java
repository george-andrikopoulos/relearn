package controls;

import java.util.Objects;
import net.jqwik.api.Arbitrary;
import net.jqwik.api.ForAll;
import net.jqwik.api.Property;
import net.jqwik.api.Provide;

/** Implement it and give values(). Draw from a small set, so that equal pairs are common. */
public interface EqualityLaws<T extends Comparable<? super T>> {
  Arbitrary<T> values();

  @Provide
  default Arbitrary<T> value() {
    return values();
  }

  @Property
  default void equalMeansSameHash(@ForAll("value") T a, @ForAll("value") T b) {
    hold(!a.equals(b) || a.hashCode() == b.hashCode(), a, b);
  }

  @Property
  default void equalsIsSymmetric(@ForAll("value") T a, @ForAll("value") T b) {
    hold(a.equals(b) == b.equals(a), a, b);
  }

  @Property
  default void equalsIsTransitive(@ForAll("value") T a, @ForAll("value") T b, @ForAll("value") T c) {
    hold(!(a.equals(b) && b.equals(c)) || a.equals(c), a, c);
  }

  @Property
  default void orderAgreesWithEquals(@ForAll("value") T a, @ForAll("value") T b) {
    hold((a.compareTo(b) == 0) == a.equals(b), a, b);
  }

  @Property
  default void orderIsAntisymmetric(@ForAll("value") T a, @ForAll("value") T b) {
    hold(Integer.signum(a.compareTo(b)) == -Integer.signum(b.compareTo(a)), a, b);
  }

  private static void hold(boolean law, Object a, Object b) {
    if (!law) throw new AssertionError("broken by " + Objects.toString(a) + " and " + Objects.toString(b));
  }
}
