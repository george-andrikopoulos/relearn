import controls.Allocation;
final class Main {
  static int encode(long m, byte[] out) { for (int i = 0; i < 8; i++) out[i] = (byte) (m >>> 8 * i); return 8; }
  static final byte[] BUFFER = new byte[8];
  public static void main(String[] a) { Allocation.assertNone(() -> Allocation.sink(encode(42, BUFFER))); }
}
