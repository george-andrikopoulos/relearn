import java.io.*;
final class Serial {
  record Range(int lo, int hi) implements Serializable { Range { if (lo > hi) throw new IllegalArgumentException(); } }
  enum Side { BUY, SELL }
  static final class Refused extends IOException { Refused(String why) { super(why); } }
}
