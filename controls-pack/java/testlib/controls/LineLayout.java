package controls;

import java.lang.reflect.Field;
import java.util.ArrayList;
import java.util.List;
import org.openjdk.jol.info.ClassLayout;
import org.openjdk.jol.info.FieldLayout;

/** Reads the layout this JVM gave a class, and asserts that fields of different writers do not share a cache line. */
public final class LineLayout {
  /** Two lines, because some processors fetch the next one as well. */
  public static final int APART = 128;

  private LineLayout() {}

  /** Run it with the flags of production: the collector and the object header change the layout. */
  public static void assertSeparated(Class<?> type) {
    List<FieldLayout> hot = new ArrayList<>();
    List<String> by = new ArrayList<>();
    for (FieldLayout f : ClassLayout.parseClass(type).fields()) {
      WrittenBy w = writer(type, f);
      if (w == null) continue;
      for (int i = 0; i < hot.size(); i++) {
        long gap = Math.abs(hot.get(i).offset() - f.offset());
        if (!by.get(i).equals(w.value()) && gap < APART) throw new AssertionError(hot.get(i).name() + " of the " + by.get(i) + " and " + f.name() + " of the " + w.value() + " can share a line: " + gap + " bytes apart");
      }
      hot.add(f);
      by.add(w.value());
    }
    if (hot.size() < 2) throw new AssertionError("no two fields of " + type.getName() + " carry @WrittenBy");
  }

  private static WrittenBy writer(Class<?> type, FieldLayout f) {
    for (Class<?> c = type; c != null; c = c.getSuperclass()) {
      for (Field d : c.getDeclaredFields()) if (d.getName().equals(f.name()) && f.classShortName().endsWith(c.getSimpleName())) return d.getAnnotation(WrittenBy.class);
    }
    return null;
  }
}
