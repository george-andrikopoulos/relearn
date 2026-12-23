import java.io.*; import java.nio.file.*;
final class Close {
  long lines(Path p) throws IOException { try (var l = Files.lines(p)) { return l.count(); } }
}
