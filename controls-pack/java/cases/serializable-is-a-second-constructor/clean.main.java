import java.io.*; import java.nio.charset.StandardCharsets;
final class Main {
  record Range(int lo, int hi) implements Serializable { Range { if (lo > hi) throw new IllegalArgumentException("lo above hi"); } }
  public static void main(String[] a) throws Exception {
    var out = new ByteArrayOutputStream(); try (var o = new ObjectOutputStream(out)) { o.writeObject(new Range(0x01010101, 0x02020202)); }
    byte[] b = out.toByteArray(); String s = new String(b, StandardCharsets.ISO_8859_1); b[s.indexOf("\1\1\1\1")] = 9; // lo is now above hi
    try (var in = new ObjectInputStream(new ByteArrayInputStream(b))) { in.readObject(); } catch (InvalidObjectException e) { if (String.valueOf(e.getMessage()).contains("lo above hi")) return; throw e; }
    throw new AssertionError("accepted");
  }
}
