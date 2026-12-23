import java.io.*; import java.nio.file.*; import java.util.concurrent.*;
final class Close {
  int never(Path p) throws IOException { InputStream in = Files.newInputStream(p); return in.read(); }                                        // expect: never closed
  int happyOnly(Path p) throws IOException { InputStream in = new FileInputStream(p.toFile()); int b = in.read(); in.close(); return b; }     // expect: managed by try-with-resource
  int inFinally(Path p) throws IOException { InputStream in = new FileInputStream(p.toFile()); try { return in.read(); } finally { in.close(); } } // expect: managed by try-with-resource
  long lines(Path p) throws IOException { return Files.lines(p).count(); }                                                                    // expect: never closed
  int pool() throws Exception { ExecutorService ex = Executors.newFixedThreadPool(2); return ex.submit(() -> 1).get(); }                      // expect: never closed
  void handed(Path p) throws IOException { take(Files.newInputStream(p)); }                                                                   // expect: Mandatory close of resource
  void take(InputStream i) { }
  private final InputStream field;                                                                                                            // expect: mark resource fields as '@Owning'
  Close(Path p) throws IOException { field = Files.newInputStream(p); }
  int read() throws IOException { return field.read(); }
}
