final class Seal {
  enum E { A, B } sealed interface O permits L, M {} record L() implements O {} record M() implements O {}
  int statement(E e) { return switch (e) { case A -> 1; case B -> 2; }; }
  int sealed(O o) { return switch (o) { case L l -> 1; case M m -> 2; }; }
}
