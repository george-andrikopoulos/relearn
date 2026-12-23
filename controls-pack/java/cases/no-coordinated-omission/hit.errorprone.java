import java.util.function.ObjLongConsumer;
import org.HdrHistogram.*;
final class Load {
  void one(Histogram h, long took) { h.recordValue(took); }                        // expect: RawHistogram
  void two(Recorder r, long took) { r.recordValue(took); }                         // expect: RawHistogram
  ObjLongConsumer<Histogram> ref() { return Histogram::recordValue; }              // expect: RawHistogram
}
