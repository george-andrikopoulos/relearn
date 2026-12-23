// fails-with: Observed forbidden state
import java.lang.invoke.*;
import org.openjdk.jcstress.annotations.*; import org.openjdk.jcstress.infra.results.II_Result;
import static org.openjdk.jcstress.annotations.Expect.*;
@JCStressTest @State @Outcome(id = {"0, 1", "1, 0", "1, 1"}, expect = ACCEPTABLE) @Outcome(id = "0, 0", expect = FORBIDDEN, desc = "both think they were first")
public class FirstOfTwo {
  static final VarHandle X, Y;
  static { try { var l = MethodHandles.lookup(); X = l.findVarHandle(FirstOfTwo.class, "x", int.class); Y = l.findVarHandle(FirstOfTwo.class, "y", int.class); } catch (ReflectiveOperationException e) { throw new ExceptionInInitializerError(e); } }
  int x, y;
  @Actor public void one(II_Result r) { X.setRelease(this, 1); r.r1 = (int) Y.getAcquire(this); }
  @Actor public void two(II_Result r) { Y.setRelease(this, 1); r.r2 = (int) X.getAcquire(this); }
}
