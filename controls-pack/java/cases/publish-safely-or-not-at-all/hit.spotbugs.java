final class Counts {
  private int hits;
  private static Object shared;
  synchronized void add() { hits++; }
  synchronized void add2() { hits += 2; }
  synchronized int read() { return hits; }
  int peek() { return hits; }                                                     // expect: IS2_INCONSISTENT_SYNC
  static Object lazy() { if (shared == null) shared = new Object(); return shared; } // expect: LI_LAZY_INIT_STATIC
}
