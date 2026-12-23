import controls.DesignedForExtension;
final class Basket { void add(int x) { } void addAll(int a, int b) { add(a); add(b); } }
@DesignedForExtension(selfUse = "addAll calls add once for each argument") class Open { void add(int x) { } void addAll(int a, int b) { add(a); add(b); } }
abstract sealed class Shape permits Dot { abstract int area(); }
final class Dot extends Shape { @Override int area() { return 0; } }
