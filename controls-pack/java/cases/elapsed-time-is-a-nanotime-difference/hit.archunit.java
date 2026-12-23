// fails-with: a clock is read through Stopwatch, Deadline or WallTime
import com.tngtech.archunit.core.importer.ClassFileImporter;
final class Wait { boolean over(long end) { return System.currentTimeMillis() > end; } }
final class Main {
  public static void main(String[] a) { controls.ArchRules.CLOCK.check(new ClassFileImporter().importPackages(Main.class.getPackageName())); }
}
