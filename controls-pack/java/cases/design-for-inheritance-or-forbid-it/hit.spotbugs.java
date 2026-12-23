class Listener {
  private final int size;
  Listener() { size = first(); }                                                  // expect: MC_OVERRIDABLE_METHOD_CALL_IN_CONSTRUCTOR
  protected int first() { return 1; }
  int size() { return size; }
}
