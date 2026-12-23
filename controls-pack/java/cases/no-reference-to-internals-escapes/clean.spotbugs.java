import java.util.*;
public final class Order {
  private final List<String> legs; private final int[] sizes = {1, 2};
  public Order(List<String> l) { this.legs = List.copyOf(l); }
  public List<String> legs() { return legs; }
  public int[] sizes() { return sizes.clone(); }
}
