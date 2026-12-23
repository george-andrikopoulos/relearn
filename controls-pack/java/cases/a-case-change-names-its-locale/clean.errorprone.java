import java.text.*; import java.util.*;
final class Case {
  boolean same(String a) { return a.toLowerCase(Locale.ROOT).equals("info"); }
  boolean same2(String a) { return a.equalsIgnoreCase("info"); }
  String wire(int i) { return "i=" + i; }
  String wire2(double d) { return String.format(Locale.ROOT, "%.1f", d); }
  String price(double d) { return new DecimalFormat("0.00", DecimalFormatSymbols.getInstance(Locale.ROOT)).format(d); }
  void hex(int i) { System.out.printf("%x %s%n", i, "a"); }
}
