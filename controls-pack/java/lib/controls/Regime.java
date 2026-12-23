package controls;

import java.lang.annotation.*;

/** Whether a benchmark measures warm or cold code. The check BenchmarkRegime compares it with the JMH settings. */
@Documented
@Target({ElementType.METHOD, ElementType.TYPE})
@Retention(RetentionPolicy.CLASS)
public @interface Regime {
  Heat value();

  /** The path in production that runs this way. */
  String production();

  /** WARM: compiled and in cache. COLD: the first run is the measurement. */
  enum Heat { WARM, COLD }
}
