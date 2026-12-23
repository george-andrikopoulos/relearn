final class Sums {
  long month(int days) { return days * 24 * 60 * 60 * 1000; }                      // expect: IntLongMath
  long late(int a, int b) { return (long) (a * b); }                               // expect: NarrowCalculation
  int year() { return 365 * 24 * 60 * 60 * 1000; }                                  // expect: ConstantOverflow
  int slot(Object key, int n) { return Math.abs(key.hashCode()) % n; }             // expect: MathAbsoluteNegative
}
final class Orders implements java.util.Comparator<Long> {
  @Override public int compare(Long x, Long y) { return (int) (x - y); }           // expect: BadComparable
}
