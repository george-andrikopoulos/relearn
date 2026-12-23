import java.io.*; import java.nio.file.*; import java.util.concurrent.*;
import org.eclipse.jdt.annotation.Owning;
final class Close implements AutoCloseable {
  @Owning private final InputStream field;
  Close(Path p) throws IOException { field = Files.newInputStream(p); }
  @Override public void close() throws IOException { field.close(); }
  int read() throws IOException { return field.read(); }
  static int one(Path p) throws IOException { try (InputStream in = Files.newInputStream(p)) { return in.read(); } }
  static long lines(Path p) throws IOException { try (var l = Files.lines(p)) { return l.count(); } }
  static int pool() throws Exception { try (ExecutorService ex = Executors.newFixedThreadPool(2)) { return ex.submit(() -> 1).get(); } }
  static void handed(Path p) throws IOException { take(Files.newInputStream(p)); }
  static void take(@Owning InputStream i) throws IOException { try (i) { i.read(); } }
  static int bytes() { return new ByteArrayInputStream(new byte[1]).read(); }
}
