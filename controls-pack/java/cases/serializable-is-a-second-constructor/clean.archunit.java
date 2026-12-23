import com.tngtech.archunit.core.importer.ClassFileImporter;
record Range(int low, int high) implements java.io.Serializable { }
enum Side { BUY, SELL }
final class NoRange extends Exception { }
final class Main {
  public static void main(String[] a) { controls.ArchRules.SERIALIZABLE.check(new ClassFileImporter().importPackages(Main.class.getPackageName())); }
}
