final class Sums {
  long month(int days) { return days * 24L * 60 * 60 * 1000; }
  boolean room(int count, int limit, int end) { return count <= limit - end; }
  int exact(int a, int b) { return Math.addExact(a, b); }
  int slot(Object key, int n) { return Math.floorMod(key.hashCode(), n); }
  int order(long x, long y) { return Long.compare(x, y); }
}
