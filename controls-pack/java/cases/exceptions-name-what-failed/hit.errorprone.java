import java.io.*;
final class Exc {
  void empty(Reader r) { try { r.read(); } catch (IOException e) { } }                                              // expect: EmptyCatch
  void lost(Reader r) { try { r.read(); } catch (IOException e) { throw new IllegalStateException("failed"); } }    // expect: UnusedException
  void wide(Reader r) { try { r.read(); } catch (Exception e) { throw new IllegalStateException(e); } }             // expect: CatchesEverything
  int fin(Reader r) throws IOException { try { return r.read(); } finally { return 1; } }                           // expect: Finally
  void any(Reader r) throws Exception { r.read(); }                                                                 // expect: ThrowsEverything
  void opaque() { throw new RuntimeException("x"); }                                                                // expect: ThrowSpecificExceptions
  void told(Reader r) { try { r.read(); } catch (IOException e) { throw new IllegalStateException("failed: " + e.getMessage()); } } // expect: CauseDropped
  void text(Reader r) { try { r.read(); } catch (IOException e) { throw new IllegalStateException("failed: " + e); } } // expect: CauseDropped
}
