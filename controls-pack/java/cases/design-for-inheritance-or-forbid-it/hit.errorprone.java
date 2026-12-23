class Basket { void add(int x) { } void addAll(int a, int b) { add(a); add(b); } }    // expect: ClassLeftOpen
abstract class Shape { abstract int area(); }                                         // expect: ClassLeftOpen
