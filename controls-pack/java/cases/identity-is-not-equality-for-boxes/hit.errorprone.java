import java.util.*;
final class Boxes {
  boolean ints(Integer a, Integer b) { return a == b; }                            // expect: BoxedPrimitiveEquality
  boolean longs(Long a, Long b) { return a != b; }                                 // expect: BoxedPrimitiveEquality
  boolean strings(String a, String b) { return a == b; }                           // expect: ReferenceEquality
  boolean built(StringBuilder a) { return a.toString() == "x"; }                   // expect: ReferenceEquality
  boolean mixed(Long a, Integer b) { return Objects.equals(a, b); }                // expect: EqualsIncompatibleType
  boolean oneSided(Object a, Integer b) { return a == b; }                         // expect: ReferenceEquality
  private static final Integer LIMIT = 1000;
  boolean constant(Integer a) { return a == LIMIT; }                               // expect: BoxedPrimitiveEquality
  boolean field(Object a) { return a == LIMIT; }                                   // expect: ReferenceEquality
  boolean cast(String a, String b) { return (Object) a == (Object) b; }            // expect: ReferenceEquality
  <T> boolean generic(T a, T b) { return a != b; }                                 // expect: ReferenceEquality
  boolean numbers(Number a, Number b) { return a == b; }                           // expect: ReferenceEquality
  boolean literal(String a) { return a == "x"; }                                   // expect: ReferenceEquality
  boolean elements(Integer[] a) { return a[0] == a[1]; }                           // expect: ReferenceEquality
}
