import com.tngtech.archunit.core.importer.ClassFileImporter;
final class Refresh {
  Object start(java.util.concurrent.ScheduledExecutorService s, Runnable r) { return controls.Repeating.every(s, java.time.Duration.ofSeconds(5), r, Throwable::printStackTrace); }
  Object once(java.util.concurrent.ScheduledExecutorService s, Runnable r) { return s.schedule(r, 1, java.util.concurrent.TimeUnit.SECONDS); }
}
final class Main {
  public static void main(String[] a) { controls.ArchRules.REPEATING.check(new ClassFileImporter().importPackages(Main.class.getPackageName())); }
}
