package controls;

import java.lang.annotation.*;

/** The role of the thread that writes this field. LineLayout keeps fields of different writers on different lines. */
@Documented
@Target(ElementType.FIELD)
@Retention(RetentionPolicy.RUNTIME)
public @interface WrittenBy {
  String value();
}
