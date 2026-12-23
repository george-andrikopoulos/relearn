public class Listener {
  private final int size;
  public Listener() { size = first(); }                                           // expect: compiler.warn.possible.this.escape
  public int first() { return 1; }
  public int size() { return size; }
}
