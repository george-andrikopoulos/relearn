import java.util.*;
final class Internals {
  public static final String[] NAMES = {"a"};                                     // expect: MutablePublicArray
  record Trade(List<String> legs) {}                                              // expect: MutableKey
}
