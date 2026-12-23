import com.tngtech.archunit.core.importer.ClassFileImporter;
final class Wait { boolean over(controls.Deadline end) { return end.passed(); } }
final class Main {
  public static void main(String[] a) { controls.ArchRules.CLOCK.check(new ClassFileImporter().importPackages(Main.class.getPackageName())); }
}
