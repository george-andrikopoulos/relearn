final class Orders {
  sealed interface Order permits Limit, Market, Stop {}
  record Limit(long price) implements Order {} record Market(long quantity) implements Order {} record Stop(long trigger) implements Order {}
  long of(Order o) { return switch (o) { case Limit l -> l.price(); case Market m -> m.quantity(); }; }    // expect: compiler.err.not.exhaustive
}
