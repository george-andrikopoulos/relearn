import java.util.*;
final class Internals {
  public static final List<String> NAMES = List.of("a");
  record Trade(List<String> legs) { Trade { legs = List.copyOf(legs); } }
}
