import java.io.*; import java.nio.file.*;
final class Close {
  long lines(Path p) throws IOException { return Files.lines(p).count(); }       // expect: StreamResourceLeak
  int first(Path p, String charset) throws IOException {
    try (var r = new InputStreamReader(Files.newInputStream(p), charset)) { return r.read(); }                       // expect: ResourceInArgument
  }
  int zipped(File f) throws IOException {
    try (var in = new java.util.zip.GZIPInputStream(new BufferedInputStream(new FileInputStream(f)))) { return in.read(); } // expect: ResourceInArgument
  }
}
