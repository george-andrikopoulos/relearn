package controls;

import java.lang.annotation.*;

/**
 * This method runs under a latency bound. The checks HotPathAllocates, HotPathLeaves and HotPathRetries hold it, and
 * every method it calls must carry the mark too. On a class it marks every method.
 */
@Documented
@Target({ElementType.METHOD, ElementType.TYPE})
@Retention(RetentionPolicy.CLASS)
public @interface HotPath {}
