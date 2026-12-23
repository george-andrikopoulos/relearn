// fails-with: bytes allocated
import controls.Allocation;
final class Main {
  static byte[] encode(long m) { byte[] out = new byte[8]; for (int i = 0; i < 8; i++) out[i] = (byte) (m >>> 8 * i); return out; }
  static volatile byte[] sent;
  public static void main(String[] a) { Allocation.assertNone(() -> sent = encode(42)); }
}
