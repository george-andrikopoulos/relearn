import java.io.*; import java.util.concurrent.TimeoutException;
final class Exc {
  static final class LoadFailed extends IOException { final String id; LoadFailed(String id, Throwable cause) { super("loading " + id, cause); this.id = id; } }
  int load(String id, Reader r) throws LoadFailed { try { return r.read(); } catch (IOException e) { throw new LoadFailed(id, e); } }
  int two(Reader r, boolean b) { try { if (b) throw new TimeoutException(); return r.read(); } catch (IOException | TimeoutException e) { return -1; } }
  int undo(Reader r) throws IOException { try { return r.read(); } catch (Throwable t) { back(); throw t; } }
  void back() { }
}
