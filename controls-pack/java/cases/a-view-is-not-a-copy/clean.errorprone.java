import java.util.*;
final class Views {
  private final List<Integer> kept; private final Set<Integer> keys;
  Views(List<Integer> l, Map<Integer, Integer> m) { kept = List.copyOf(l); keys = Set.copyOf(m.keySet()); }
  List<Integer> add() { List<Integer> l = new ArrayList<>(Arrays.asList(1, 2)); l.add(3); return l; }
  void set(Integer[] a) { List<Integer> l = Arrays.asList(a); l.set(0, 1); }
  void loop(List<Integer> l) { l.removeIf(i -> i > 3); }
  int size() { return kept.size() + keys.size(); }
}
