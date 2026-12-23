import controls.Regime;
import org.openjdk.jmh.annotations.*;
@State(Scope.Thread) final class Bench {
  private long x = 7;
  @Regime(value = Regime.Heat.COLD, production = "the first order after the open") @BenchmarkMode(Mode.SingleShotTime) @Warmup(iterations = 0) @Measurement(iterations = 1) @Fork(50) @Benchmark public long cold() { return x * 3; }
  @Regime(value = Regime.Heat.WARM, production = "each tick") @BenchmarkMode(Mode.SampleTime) @Warmup(iterations = 5) @Benchmark public long warm() { return x * 3; }
}
