// fails-with: a class that is not a record is not Serializable
import com.tngtech.archunit.core.importer.ClassFileImporter;
final class Range implements java.io.Serializable { int low, high; }
final class Main {
  public static void main(String[] a) { controls.ArchRules.SERIALIZABLE.check(new ClassFileImporter().importPackages(Main.class.getPackageName())); }
}
