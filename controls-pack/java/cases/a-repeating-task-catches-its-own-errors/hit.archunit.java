// fails-with: a repeating task goes through controls.Repeating
import com.tngtech.archunit.core.importer.ClassFileImporter;
interface Schedule { Object on(Runnable r, long wait, long period, java.util.concurrent.TimeUnit u); }
final class Refresh { Schedule how(java.util.concurrent.ScheduledExecutorService s) { return s::scheduleAtFixedRate; } }
final class Main {
  public static void main(String[] a) { controls.ArchRules.REPEATING.check(new ClassFileImporter().importPackages(Main.class.getPackageName())); }
}
