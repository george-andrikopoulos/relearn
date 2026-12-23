package controls;

import static com.tngtech.archunit.lang.syntax.ArchRuleDefinition.classes;
import static com.tngtech.archunit.lang.syntax.ArchRuleDefinition.noClasses;

import com.tngtech.archunit.base.DescribedPredicate;
import com.tngtech.archunit.core.domain.JavaAccess;
import com.tngtech.archunit.core.domain.JavaClass;
import com.tngtech.archunit.lang.ArchRule;
import java.io.Serializable;
import java.util.List;
import java.util.Set;

/**
 * The bans of errorprone.flags that need no more than the name of the called method, read from bytecode. They also see
 * what Error Prone cannot: Kotlin, Groovy and code written by an annotation processor. Run them from one test:
 * {@code for (ArchRule r : ArchRules.ALL) r.check(new ClassFileImporter().importPackages("com.example"))}.
 */
public final class ArchRules {
  private ArchRules() {}

  /** Rule a-repeating-task-catches-its-own-errors. */
  public static final ArchRule REPEATING = bare("a repeating task goes through controls.Repeating",
      c -> c.owner.isAssignableTo("java.util.concurrent.ScheduledExecutorService") && Set.of("scheduleAtFixedRate", "scheduleWithFixedDelay").contains(c.name)
          || c.owner.isAssignableTo("java.util.Timer"));

  /** Rule a-case-change-names-its-locale. String.format is banned without a Locale whatever the format says. */
  public static final ArchRule LOCALE = bare("a case change and a format name their locale",
      c -> c.owner.isEquivalentTo(String.class) && Set.of("toLowerCase", "toUpperCase", "format", "formatted").contains(c.name)
          && (c.parameters.isEmpty() || !c.parameters.get(0).equals("java.util.Locale")));

  /** Rule elapsed-time-is-a-nanotime-difference. */
  public static final ArchRule CLOCK = bare("a clock is read through Stopwatch, Deadline or WallTime",
      c -> c.owner.isEquivalentTo(System.class) && Set.of("currentTimeMillis", "nanoTime").contains(c.name)
          || c.owner.getPackageName().equals("java.time") && c.name.equals("now"));

  /** Rule serializable-is-a-second-constructor. */
  public static final ArchRule SERIALIZABLE = classes()
      .that().areNotEnums().and().areNotRecords().and().areNotInterfaces().and().areNotAnonymousClasses().and().areNotAssignableTo(Throwable.class)
      .should().notBeAssignableTo(Serializable.class).as("a class that is not a record is not Serializable").allowEmptyShould(true);

  public static final List<ArchRule> ALL = List.of(REPEATING, LOCALE, CLOCK, SERIALIZABLE);

  private record Called(JavaClass owner, String name, List<String> parameters) {}

  private interface Ban {
    boolean covers(Called c);
  }

  private static ArchRule bare(String says, Ban ban) {
    DescribedPredicate<JavaAccess<?>> banned = DescribedPredicate.describe(says, a -> {
      var t = a.getTarget();
      List<String> p = t instanceof com.tngtech.archunit.core.domain.AccessTarget.CodeUnitAccessTarget u
          ? u.getRawParameterTypes().stream().map(JavaClass::getName).toList() : List.of();
      return ban.covers(new Called(t.getOwner(), t.getName(), p));
    });
    return noClasses().that().resideOutsideOfPackage("controls..").should().accessTargetWhere(banned).as(says).allowEmptyShould(true);
  }
}
