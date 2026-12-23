import controls.Regime;
import org.openjdk.jmh.annotations.*;
@State(Scope.Thread) final class Bench {
  private long x = 7;
  @Benchmark public long unsaid() { return x * 3; }                                // expect: BenchmarkRegime
  @Regime(value = Regime.Heat.COLD, production = "the first order after the open") @BenchmarkMode(Mode.AverageTime) @Benchmark public long cold() { return x * 3; } // expect: BenchmarkRegime
  @Regime(value = Regime.Heat.WARM, production = "each tick") @Warmup(iterations = 0) @Benchmark public long warm() { return x * 3; } // expect: BenchmarkRegime
}
