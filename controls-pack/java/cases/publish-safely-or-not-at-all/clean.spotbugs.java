final class Counts {
  private int hits;
  private static final Object SHARED = new Object();
  synchronized void add() { hits++; }
  synchronized int read() { return hits; }
  static Object eager() { return SHARED; }
}
