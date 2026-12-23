// fails-with: Observed forbidden state
import org.openjdk.jcstress.annotations.*; import org.openjdk.jcstress.infra.results.II_Result;
import static org.openjdk.jcstress.annotations.Expect.*;
@JCStressTest @State @Outcome(id = {"0, 0", "1, 1", "0, 1"}, expect = ACCEPTABLE) @Outcome(id = "1, 0", expect = FORBIDDEN, desc = "the flag without the data")
public class Handover {
  int data, ready;
  @Actor public void writer() { data = 1; ready = 1; }
  @Actor public void reader(II_Result r) { r.r1 = ready; r.r2 = data; }
}
