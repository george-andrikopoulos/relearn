import java.io.*; import java.nio.file.*;
final class Close {
  long lines(Path p) throws IOException { return Files.lines(p).count(); }       // expect: StreamResourceLeak
}
