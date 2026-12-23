import java.util.*;
final class Views {
  private final List<Integer> kept; private final Collection<Integer> values; private final List<Integer> window;
  Views(List<Integer> l, Map<Integer, Integer> m) {
    kept = Collections.unmodifiableList(l);                                        // expect: ViewKept
    values = m.values();                                                          // expect: ViewKept
    window = l.subList(0, 1);                                                     // expect: ViewKept
  }
  void add() { Arrays.asList(1, 2).add(3); }                                       // expect: FixedCollectionChanged
  void add2() { List<Integer> l = List.of(1); l.add(2); }                          // expect: FixedCollectionChanged
  void loop(List<Integer> l) { for (Integer i : l) { l.remove(i); } }              // expect: ModifyCollectionInEnhancedForLoop
  int size() { return kept.size() + values.size() + window.size(); }
}
