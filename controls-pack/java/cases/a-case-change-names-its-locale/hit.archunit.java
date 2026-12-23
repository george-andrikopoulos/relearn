// fails-with: a case change and a format name their locale
import com.tngtech.archunit.core.importer.ClassFileImporter;
final class Header { java.util.function.UnaryOperator<String> key() { return String::toLowerCase; } }
final class Main {
  public static void main(String[] a) { controls.ArchRules.LOCALE.check(new ClassFileImporter().importPackages(Main.class.getPackageName())); }
}
