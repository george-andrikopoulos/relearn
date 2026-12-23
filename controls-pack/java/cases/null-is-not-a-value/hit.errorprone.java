import java.util.*;
final class Nulls {
  private final Map<String, String> m = new HashMap<>();
  String find(String id) { if (id.isEmpty()) return null; return id; }            // expect: NullAway
  int use(String id) { return m.get(id).length(); }                               // expect: NullAway
  List<String> all() { return null; }                                             // expect: NullAway
  Optional<String> opt() { return null; }                                         // expect: NullAway
  String found(String id) { return m.get(id); }                                   // expect: NullAway
  private String never;                                                           // expect: NullAway
  String never() { return never; }
  int unbox(boolean b) { Integer i = b ? 1 : null; return i; }                    // expect: NullAway
}
