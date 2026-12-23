import java.util.*;
public final class Order {
  private final List<String> legs; private final int[] sizes = {1, 2};
  public Order(List<String> l) { this.legs = l; }                                 // expect: EI_EXPOSE_REP2
  public List<String> legs() { return legs; }                                     // expect: EI_EXPOSE_REP
  public int[] sizes() { return sizes; }                                          // expect: EI_EXPOSE_REP
}
