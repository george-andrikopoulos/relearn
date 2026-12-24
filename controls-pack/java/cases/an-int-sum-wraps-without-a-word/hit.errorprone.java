final class Sums {
  long month(int days) { return days * 24 * 60 * 60 * 1000; }                      // expect: IntLongMath
  long late(int a, int b) { return (long) (a * b); }                               // expect: NarrowCalculation
  int year() { return 365 * 24 * 60 * 60 * 1000; }                                  // expect: ConstantOverflow
  int slot(Object key, int n) { return Math.abs(key.hashCode()) % n; }             // expect: MathAbsoluteNegative
  void take(int count, int limit, int end) { if (end + count > limit) throw new IndexOutOfBoundsException(); }  // expect: SumCompared
  int end(int start, int length, int size) {
    int end = start + length;                                                       // expect: SumCompared
    if (end > size) end = size;
    return end;
  }
}
final class Orders implements java.util.Comparator<Long> {
  @Override public int compare(Long x, Long y) { return (int) (x - y); }           // expect: BadComparable
}
