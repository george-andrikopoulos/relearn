final class Sums {
  long month(int days) { return days * 24L * 60 * 60 * 1000; }
  boolean room(int count, int limit, int end) { return count <= limit - end; }
  int exact(int a, int b) { return Math.addExact(a, b); }
  int slot(Object key, int n) { return Math.floorMod(key.hashCode(), n); }
  int order(long x, long y) { return Long.compare(x, y); }
  void take(int count, int limit, int end) { if (count > limit - end) throw new IndexOutOfBoundsException(); }
  int end(int start, int length, int size) { return (int) Math.min((long) start + length, size); }
  boolean last(int i, int n) { if (i + 1 >= n) return true; return false; }
}
