import java.text.*; import java.util.*; import java.util.function.*;
final class Case {
  boolean same(String a) { return a.toLowerCase().equals("info"); }             // expect: LocaleLeftOut
  String up(String a) { return a.toUpperCase(); }                              // expect: LocaleLeftOut
  Function<String, String> ref = String::toUpperCase;                          // expect: LocaleLeftOut
  String wire(int i) { return String.format("i=%d", i); }                      // expect: LocaleLeftOut DefaultLocale
  String wire2(int i) { return "i=%d".formatted(i); }                          // expect: LocaleLeftOut DefaultLocale
  String price(double d) { return new DecimalFormat("0.00").format(d); }       // expect: DefaultLocale
  void print(int i) { System.out.printf("%d", i); }                            // expect: LocaleLeftOut
}
