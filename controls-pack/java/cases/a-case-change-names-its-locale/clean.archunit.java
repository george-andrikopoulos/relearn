import com.tngtech.archunit.core.importer.ClassFileImporter;
final class Header { String key(String s) { return s.toLowerCase(java.util.Locale.ROOT) + String.format(java.util.Locale.ROOT, "%d", 1); } }
final class Main {
  public static void main(String[] a) { controls.ArchRules.LOCALE.check(new ClassFileImporter().importPackages(Main.class.getPackageName())); }
}
