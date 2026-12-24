import java.io.*; import java.nio.file.*;
final class Close {
  long lines(Path p) throws IOException { try (var l = Files.lines(p)) { return l.count(); } }
  int first(Path p, String charset) throws IOException {
    try (var in = Files.newInputStream(p); var r = new InputStreamReader(in, charset)) { return r.read(); }
  }
  int buffered(Path p) throws IOException { try (var in = new BufferedInputStream(Files.newInputStream(p))) { return in.read(); } }
  int memory(byte[] b) throws IOException { try (var in = new java.util.zip.GZIPInputStream(new ByteArrayInputStream(b))) { return in.read(); } }
}
