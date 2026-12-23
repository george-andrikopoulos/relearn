package controls;

/**
 * What a poll found. A queue that publishes with two stores has a moment that is neither full nor empty, and it gets an
 * answer of its own. Switch over it without default: javac then asks for all three.
 */
public enum PollState {
  /** An item was handed over. */
  ITEM,
  /** Drained: the caller may park. */
  EMPTY,
  /** A producer is between its two stores: spin, never park. */
  NOT_YET
}
