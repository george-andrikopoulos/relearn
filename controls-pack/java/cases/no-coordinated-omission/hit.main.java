// fails-with: the stall is missing
import org.HdrHistogram.Histogram;
final class Main {
  static int n;
  static void request() { if (++n == 50) try { Thread.sleep(400); } catch (InterruptedException e) { throw new IllegalStateException(e); } }
  public static void main(String[] a) throws Exception { // 200 a second for a second, a stall of 400 ms: 80 requests are late
    Histogram h = new Histogram(3);
    for (int i = 0; i < 200; i++) { long t = System.nanoTime(); request(); h.recordValue(System.nanoTime() - t); }
    if (h.getValueAtPercentile(90) < 100_000_000) throw new AssertionError("the stall is missing: p90 is " + h.getValueAtPercentile(90) / 1000 + " us");
  }
}
