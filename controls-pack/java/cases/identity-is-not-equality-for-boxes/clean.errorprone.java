import java.util.*;
final class Boxes {
  enum Side { BUY, SELL } private static final Object STOP = new Object();
  boolean ints(Integer a, Integer b) { return a.equals(b); }
  boolean prim(int a, int b) { return a == b; }
  boolean one(Integer a) { return a == 1; }
  boolean side(Side a, Side b) { return a == b; }
  boolean stop(Object a) { return a == STOP; }
  boolean hidden(Object a, Object b) { return a.equals(b); }
  boolean text(String a, String b) { return Objects.equals(a, b); }
}
