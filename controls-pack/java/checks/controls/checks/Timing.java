package controls.checks;

import static controls.checks.Base.*;

import com.google.errorprone.BugPattern;
import com.google.errorprone.BugPattern.SeverityLevel;
import com.google.errorprone.VisitorState;
import com.google.errorprone.bugpatterns.BugChecker;
import com.google.errorprone.matchers.Description;
import com.google.errorprone.util.ASTHelpers;
import com.sun.source.tree.*;
import com.sun.source.util.TreeScanner;
import com.sun.tools.javac.code.Attribute;
import com.sun.tools.javac.code.Symbol;
import com.sun.tools.javac.code.Symbol.ClassSymbol;
import com.sun.tools.javac.code.Symbol.MethodSymbol;
import com.sun.tools.javac.code.Symbol.VarSymbol;
import java.util.*;
import java.util.function.Predicate;

/** Clocks, histograms and benchmarks. */
public final class Timing {
  private Timing() {}

  static boolean wall(MethodSymbol m, VisitorState s) {
    if (m == null) return false;
    String o = owner(m), n = m.name.toString();
    return o.equals("java.lang.System") && n.equals("currentTimeMillis") || o.equals("java.time.Instant") && n.equals("now")
        || isA(m.owner.type, "java.time.Clock", s) && (n.equals("millis") || n.equals("instant"));
  }

  static boolean nano(MethodSymbol m, VisitorState s) {
    return m != null && owner(m).equals("java.lang.System") && m.name.contentEquals("nanoTime");
  }

  /** A reading of the clock, a reading plus something, or a variable that this file sets to one. */
  static boolean reading(ExpressionTree e, Predicate<MethodSymbol> clock, VisitorState s, int depth) {
    e = ASTHelpers.stripParentheses(e);
    if (depth > 3) return false;
    if (e instanceof TypeCastTree c) return reading(c.getExpression(), clock, s, depth);
    if (e instanceof MethodInvocationTree m) {
      MethodSymbol sym = ASTHelpers.getSymbol(m);
      if (clock.test(sym)) return true;
      // Instant.now().plus(..), Instant.now().toEpochMilli()
      return owner(sym).equals("java.time.Instant") && !sym.isStatic() && ASTHelpers.getReceiver(m) != null && Set.of("plus", "minus", "plusMillis", "plusSeconds", "plusNanos", "minusMillis", "minusSeconds", "toEpochMilli", "getEpochSecond").contains(sym.name.toString()) && reading(ASTHelpers.getReceiver(m), clock, s, depth);
    }
    if (e instanceof BinaryTree b && b.getKind() == Tree.Kind.PLUS) return reading(b.getLeftOperand(), clock, s, depth) || reading(b.getRightOperand(), clock, s, depth);
// A minus gives a duration far more often than another point in time, so it does not count as a reading.
    if (!(ASTHelpers.getSymbol(e) instanceof VarSymbol var) || var.getKind() == javax.lang.model.element.ElementKind.PARAMETER) return false;
    if (e instanceof MemberSelectTree ms && !ms.getExpression().toString().equals("this")) return false; // a stamp another object keeps
    boolean[] r = new boolean[1];
    new TreeScanner<Void, Void>() {
      void value(ExpressionTree x) { if (x != null && !r[0]) r[0] = reading(x, clock, s, depth + 1); }
      @Override public Void visitVariable(VariableTree t, Void v) { if (var.equals(ASTHelpers.getSymbol(t))) value(t.getInitializer()); return super.visitVariable(t, v); }
      @Override public Void visitAssignment(AssignmentTree t, Void v) { if (var.equals(ASTHelpers.getSymbol(t.getVariable()))) value(t.getExpression()); return super.visitAssignment(t, v); }
    }.scan(s.getPath().getCompilationUnit(), null);
    return r[0];
  }

  private static final Set<Tree.Kind> ORDER = EnumSet.of(Tree.Kind.LESS_THAN, Tree.Kind.LESS_THAN_EQUAL, Tree.Kind.GREATER_THAN, Tree.Kind.GREATER_THAN_EQUAL);

  /** Rule elapsed-time-is-a-nanotime-difference. Both sides must be readings of this process: now minus a stored date is right. */
  @BugPattern(name = "WallClockElapsed", severity = SeverityLevel.ERROR,
      summary = "This measures time with the clock that is set and corrected. Use System.nanoTime(), Stopwatch or Deadline")
  public static final class WallClockElapsed extends BugChecker implements BugChecker.BinaryTreeMatcher, BugChecker.MethodInvocationTreeMatcher {
    @Override public Description matchBinary(BinaryTree t, VisitorState s) {
      if (t.getKind() != Tree.Kind.MINUS && !ORDER.contains(t.getKind())) return Description.NO_MATCH;
      return both(t.getLeftOperand(), t.getRightOperand(), s) ? describeMatch(t) : Description.NO_MATCH;
    }
    @Override public Description matchMethodInvocation(MethodInvocationTree t, VisitorState s) {
      MethodSymbol m = ASTHelpers.getSymbol(t);
      String o = owner(m), n = m.name.toString();
      if (o.equals("java.time.Duration") && n.equals("between")) return both(t.getArguments().get(0), t.getArguments().get(1), s) ? describeMatch(t) : Description.NO_MATCH;
      if (o.equals("java.time.Instant") && Set.of("isBefore", "isAfter", "until").contains(n) && ASTHelpers.getReceiver(t) != null) return both(ASTHelpers.getReceiver(t), t.getArguments().get(0), s) ? describeMatch(t) : Description.NO_MATCH;
      return Description.NO_MATCH;
    }
    private static boolean both(ExpressionTree a, ExpressionTree b, VisitorState s) {
      return reading(a, m -> wall(m, s), s, 0) && reading(b, m -> wall(m, s), s, 0);
    }
  }

  /** Rule elapsed-time-is-a-nanotime-difference: the counter may start anywhere and may wrap. */
  @BugPattern(name = "NanoTimeCompared", severity = SeverityLevel.ERROR,
      summary = "nanoTime may wrap, and 0 is an ordinary value of it. Subtract first, then compare: System.nanoTime() - deadline >= 0")
  public static final class NanoTimeCompared extends BugChecker implements BugChecker.BinaryTreeMatcher, BugChecker.MethodInvocationTreeMatcher {
    @Override public Description matchBinary(BinaryTree t, VisitorState s) {
      ExpressionTree a = t.getLeftOperand(), b = t.getRightOperand();
      boolean order = ORDER.contains(t.getKind()), same = t.getKind() == Tree.Kind.EQUAL_TO || t.getKind() == Tree.Kind.NOT_EQUAL_TO;
      if (!order && !same) return Description.NO_MATCH;
      boolean l = reading(a, m -> nano(m, s), s, 0), r = reading(b, m -> nano(m, s), s, 0);
      // t == 0 ? 1 : t is the cure for the reserved value, not the mistake.
      boolean cure = ASTHelpers.findEnclosingNode(s.getPath(), ConditionalExpressionTree.class) != null;
      boolean zero = !cure && (l && zero(b) || r && zero(a));
      boolean now = order && (l && direct(a, s) || r && direct(b, s));
      return order && l && r || zero || now ? describeMatch(t) : Description.NO_MATCH;
    }
    @Override public Description matchMethodInvocation(MethodInvocationTree t, VisitorState s) {
      MethodSymbol m = ASTHelpers.getSymbol(t);
      if (!(owner(m).equals("java.lang.Math") && (m.name.contentEquals("min") || m.name.contentEquals("max")) || owner(m).equals("java.lang.Long") && m.name.contentEquals("compare"))) return Description.NO_MATCH;
      return t.getArguments().stream().allMatch(a -> reading(a, x -> nano(x, s), s, 0)) ? describeMatch(t) : Description.NO_MATCH;
    }
    private static boolean direct(ExpressionTree e, VisitorState s) { return ASTHelpers.stripParentheses(e) instanceof MethodInvocationTree m && nano(ASTHelpers.getSymbol(m), s); }
    private static boolean zero(ExpressionTree e) { return ASTHelpers.constValue(e) instanceof Number n && n.longValue() == 0; }
  }

  /** Rule elapsed-time-is-a-nanotime-difference, the strict half: every reading goes through Stopwatch, Deadline or WallTime. */
  @BugPattern(name = "RawClock", severity = SeverityLevel.ERROR, summary = "A raw reading of a clock can be compared or subtracted wrongly")
  public static final class RawClock extends Threads.Raw {
    @Override String banned(MethodSymbol m, VisitorState s) {
      if (nano(m, s)) return "use Stopwatch or Deadline";
      if (wall(m, s) || owner(m).startsWith("java.time.") && m.isStatic() && m.name.contentEquals("now")
          || owner(m).equals("java.util.Date") && m.isConstructor() && m.params().isEmpty() || owner(m).equals("java.util.Calendar") && m.name.contentEquals("getInstance")) return "use WallTime for a log or a person, Stopwatch or Deadline for a duration";
      return null;
    }
  }

  /** Rule no-coordinated-omission. */
  @BugPattern(name = "RawHistogram", severity = SeverityLevel.ERROR,
      summary = "recordValue in a loop that waits for the system leaves out the worst samples. Use OpenLoop, or recordValueWithExpectedInterval")
  public static final class RawHistogram extends Threads.Raw {
    @Override String banned(MethodSymbol m, VisitorState s) {
      return owner(m).startsWith("org.HdrHistogram.") && Set.of("recordValue", "recordValueWithCount").contains(m.name.toString()) ? "nothing says when the request was due" : null;
    }
  }

  /** Rule a-measurement-matches-the-regime-it-reports: a JMH benchmark says WARM or COLD, and its settings agree. */
  @BugPattern(name = "BenchmarkRegime", severity = SeverityLevel.ERROR, summary = "A benchmark states whether it runs warm or cold, and what runs that way in production")
  public static final class BenchmarkRegime extends BugChecker implements BugChecker.MethodTreeMatcher {
    @Override public Description matchMethod(MethodTree t, VisitorState s) {
      MethodSymbol m = ASTHelpers.getSymbol(t);
      if (!hasAnnotation(m, "Benchmark")) return Description.NO_MATCH;
      Attribute.Compound regime = find(m, "Regime");
      if (regime == null) return report(this, t, "add @Regime(value = WARM or COLD, production = ..)");
      String kind = value(regime, "value"), mode = value(find(m, "BenchmarkMode"), "value"), warm = value(find(m, "Warmup"), "iterations");
      if (value(regime, "production").isBlank()) return report(this, t, "name the production path that runs this way");
      boolean shot = mode.contains("SingleShotTime");
      if (kind.endsWith("COLD")) return shot && !mode.contains("Average") && !mode.contains("Sample") && !mode.contains("Throughput") && warm.equals("0") ? Description.NO_MATCH : report(this, t, "COLD needs @BenchmarkMode(SingleShotTime) and @Warmup(iterations = 0)");
      return !shot && !mode.contains("All") && !warm.equals("0") ? Description.NO_MATCH : report(this, t, "WARM needs a warm-up, and any mode but SingleShotTime");
    }
    private static Attribute.Compound find(MethodSymbol m, String simple) {
      for (Symbol at : List.of(m, m.owner)) for (Attribute.Compound a : at.getAnnotationMirrors()) if (a.type.tsym.name.contentEquals(simple)) return a;
      return null;
    }
    private static String value(Attribute.Compound a, String name) {
      if (a != null) for (var e : a.getElementValues().entrySet()) if (e.getKey().name.contentEquals(name)) return e.getValue().getValue().toString();
      return "";
    }
  }
}
