package controls;

import java.lang.annotation.*;

/** This class may be extended. The check ClassLeftOpen asks for it on every class that is neither final nor sealed. */
@Documented
@Target(ElementType.TYPE)
@Retention(RetentionPolicy.CLASS)
public @interface DesignedForExtension {
  /** Which methods call which, and what an override must keep. */
  String selfUse();
}
