import org.jspecify.annotations.Nullable;
final class Seal {
  enum E { A, B } sealed interface O permits L, M {} record L() implements O {} record M() implements O {}
  int statement(E e) { int r = 0; switch (e) { case A: r = 1; break; } return r; }  // expect: MissingCasesInEnumSwitch
  int enumDefault(E e) { return switch (e) { case A -> 1; default -> 2; }; }        // expect: DefaultOverClosedSet
  int sealedDefault(O o) { return switch (o) { case L l -> 1; default -> 2; }; }    // expect: DefaultOverClosedSet
  int chain(O o) { if (o instanceof L) return 1; else if (o instanceof M) return 2; return 0; } // expect: InstanceofChainOverSealed
  static final class Row { private final E type; private @Nullable Long price; private @Nullable Long trigger; Row(E t) { type = t; } boolean ok() { return type == E.A && price == null && trigger == null; } } // expect: TypeTagWithNullableFields
}
