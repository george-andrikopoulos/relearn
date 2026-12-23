package controls;

import jdk.jfr.*;

/** The warm-up is over and traffic may come. DeoptReport counts from this mark. */
@Name("controls.Ready")
@Label("Warm-up finished")
@Category("Controls")
@StackTrace(false)
public final class Ready extends Event {
  private Ready() {}

  /** Call it once, after the warm-up and before the service says that it is ready. */
  public static void mark() {
    new Ready().commit();
  }
}
