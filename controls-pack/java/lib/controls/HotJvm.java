package controls;

import com.sun.management.HotSpotDiagnosticMXBean;
import java.lang.management.ManagementFactory;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;

/** Refuses to start a latency-bounded service on a JVM without the flags it relies on. See jvm.flags. */
public final class HotJvm {
  /** The heap is touched at startup, not by the first messages; Xms and Xmx are equal, so no page comes later. */
  public static final Map<String, String> RESIDENT = Map.of("AlwaysPreTouch", "true");
  /** Without it @Contended does nothing. */
  public static final Map<String, String> CONTENDED = Map.of("RestrictContended", "false");

  private HotJvm() {}

  public static void require(Map<String, String> flags) {
    HotSpotDiagnosticMXBean vm = ManagementFactory.getPlatformMXBean(HotSpotDiagnosticMXBean.class);
    List<String> wrong = new ArrayList<>();
    flags.forEach((k, v) -> {
      String is = vm.getVMOption(k).getValue();
      if (!is.equals(v)) wrong.add(k + " is " + is + ", not " + v);
    });
    if (!vm.getVMOption("InitialHeapSize").getValue().equals(vm.getVMOption("MaxHeapSize").getValue())) wrong.add("-Xms differs from -Xmx");
    if (!wrong.isEmpty()) throw new IllegalStateException(String.join("; ", wrong));
  }
}
