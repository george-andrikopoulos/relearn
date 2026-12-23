import java.util.*;
import org.jspecify.annotations.Nullable;
final class Nulls {
  private final Map<String, String> m = new HashMap<>();
  Optional<String> find(String id) { return Optional.ofNullable(m.get(id)); }
  @Nullable String raw(String id) { return m.get(id); }
  int use(String id) { String s = raw(id); return s == null ? 0 : s.length(); }
  List<String> all() { return List.of(); }
}
