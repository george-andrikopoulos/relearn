package controls.checks;

import static controls.checks.Base.*;

import com.google.errorprone.BugPattern;
import com.google.errorprone.BugPattern.SeverityLevel;
import com.google.errorprone.ErrorProneFlags;
import com.google.errorprone.VisitorState;
import com.google.errorprone.bugpatterns.BugChecker;
import com.google.errorprone.matchers.Description;
import com.google.errorprone.util.ASTHelpers;
import com.sun.source.tree.*;
import com.sun.source.util.TreeScanner;
import com.sun.tools.javac.code.Flags;
import com.sun.tools.javac.code.Symbol;
import com.sun.tools.javac.code.Symbol.ClassSymbol;
import com.sun.tools.javac.code.Symbol.MethodSymbol;
import com.sun.tools.javac.code.Symbol.VarSymbol;
import com.sun.tools.javac.code.Type;
import java.util.*;
import javax.inject.Inject;

/**
 * Methods marked @HotPath. Hot code may call only hot code and a short list of JDK methods that neither allocate, block
 * nor enter the kernel, so one annotation at the entry makes the compiler walk the whole path.
 */
public final class HotPath {
  private HotPath() {}

  static boolean hot(MethodSymbol m) {
    return hasAnnotation(m, "HotPath") || hasAnnotation(m.owner, "HotPath") && !m.isConstructor();
  }

  private abstract static class Hot extends BugChecker implements BugChecker.MethodTreeMatcher {
    @Override public Description matchMethod(MethodTree t, VisitorState s) {
      MethodSymbol m = ASTHelpers.getSymbol(t);
      if (hot(m) && t.getBody() != null) check(t, m, s);
      return Description.NO_MATCH;
    }
    abstract void check(MethodTree t, MethodSymbol m, VisitorState s);
    void at(Tree t, String why, VisitorState s) { s.reportMatch(report(this, t, why)); }
  }

  /** Rules no-allocation-on-the-hot-path and a-wrapper-type-is-not-free-here. */
  @BugPattern(name = "HotPathAllocates", severity = SeverityLevel.ERROR, summary = "A @HotPath method allocates")
  public static final class Allocates extends Hot {
    @Override void check(MethodTree t, MethodSymbol m, VisitorState s) {
      new TreeScanner<Void, Void>() {
        void box(Type to, ExpressionTree e) {
          Type from = e == null ? null : ASTHelpers.getType(e);
          if (to != null && from != null && from.isPrimitive() && !to.isPrimitive()) at(e, "boxing", s);
        }
        @Override public Void visitThrow(ThrowTree x, Void v) { return null; } // the path ends here
        @Override public Void visitNewClass(NewClassTree x, Void v) { at(x, "new " + x.getIdentifier(), s); return super.visitNewClass(x, v); }
        @Override public Void visitNewArray(NewArrayTree x, Void v) { at(x, "a new array", s); return super.visitNewArray(x, v); }
        @Override public Void visitClass(ClassTree x, Void v) { return null; }
        @Override public Void visitLambdaExpression(LambdaExpressionTree x, Void v) {
          boolean[] captures = new boolean[1];
          new TreeScanner<Void, Void>() {
            final Set<Symbol> own = new HashSet<>();
            @Override public Void visitVariable(VariableTree y, Void w) { own.add(ASTHelpers.getSymbol(y)); return super.visitVariable(y, w); }
            @Override public Void visitIdentifier(IdentifierTree y, Void w) {
              Symbol q = ASTHelpers.getSymbol(y);
              if (q instanceof VarSymbol z && (z.owner instanceof MethodSymbol && !own.contains(z) && z.getConstantValue() == null || z.owner instanceof ClassSymbol && !z.isStatic())
                  || q instanceof MethodSymbol k && !k.isStatic() || y.getName().contentEquals("this")) captures[0] = true;
              return null;
            }
          }.scan(x, null);
          if (captures[0]) at(x, "a lambda that captures", s);
          return null;
        }
        @Override public Void visitMemberReference(MemberReferenceTree x, Void v) {
          MethodSymbol r = ASTHelpers.getSymbol(x);
          if (r != null && !r.isStatic() && !r.isConstructor() && !(ASTHelpers.getSymbol(x.getQualifierExpression()) instanceof ClassSymbol)) at(x, "a method reference bound to an object", s);
          return super.visitMemberReference(x, v);
        }
        @Override public Void visitBinary(BinaryTree x, Void v) {
          if (x.getKind() == Tree.Kind.PLUS && isExactly(ASTHelpers.getType(x), "java.lang.String", s) && ASTHelpers.constValue(x) == null) { at(x, "string concatenation", s); return null; }
          return super.visitBinary(x, v);
        }
        @Override public Void visitCompoundAssignment(CompoundAssignmentTree x, Void v) {
          Type to = ASTHelpers.getType(x.getVariable());
          if (isExactly(to, "java.lang.String", s)) at(x, "string concatenation", s);
          else if (!to.isPrimitive()) at(x, "boxing", s);
          return super.visitCompoundAssignment(x, v);
        }
        @Override public Void visitUnary(UnaryTree x, Void v) {
          if (x.getKind().name().endsWith("CREMENT") && !ASTHelpers.getType(x.getExpression()).isPrimitive()) at(x, "boxing", s);
          return super.visitUnary(x, v);
        }
        @Override public Void visitEnhancedForLoop(EnhancedForLoopTree x, Void v) {
          if (!ASTHelpers.getType(x.getExpression()).hasTag(com.sun.tools.javac.code.TypeTag.ARRAY)) at(x, "an iterator", s);
          else if (!ASTHelpers.getType(x.getVariable()).isPrimitive() && s.getTypes().elemtype(ASTHelpers.getType(x.getExpression())).isPrimitive()) at(x, "boxing", s);
          return super.visitEnhancedForLoop(x, v);
        }
        @Override public Void visitVariable(VariableTree x, Void v) { box(ASTHelpers.getType(x), x.getInitializer()); return super.visitVariable(x, v); }
        @Override public Void visitAssignment(AssignmentTree x, Void v) { box(ASTHelpers.getType(x.getVariable()), x.getExpression()); return super.visitAssignment(x, v); }
        @Override public Void visitReturn(ReturnTree x, Void v) { box(m.getReturnType(), x.getExpression()); return super.visitReturn(x, v); }
        @Override public Void visitTypeCast(TypeCastTree x, Void v) { box(ASTHelpers.getType(x.getType()), x.getExpression()); return super.visitTypeCast(x, v); }
        @Override public Void visitConditionalExpression(ConditionalExpressionTree x, Void v) { Type to = ASTHelpers.getType(x); box(to, x.getTrueExpression()); box(to, x.getFalseExpression()); return super.visitConditionalExpression(x, v); }
        @Override public Void visitMethodInvocation(MethodInvocationTree x, Void v) {
          MethodSymbol c = ASTHelpers.getSymbol(x);
          if ((c.flags() & Flags.SIGNATURE_POLYMORPHIC) == 0) {
            List<VarSymbol> p = c.params();
            int n = x.getArguments().size();
            boolean spread = c.isVarArgs() && !(n == p.size() && !(ASTHelpers.getType(x.getArguments().get(n - 1)).getKind().isPrimitive())
                && ASTHelpers.isSubtype(ASTHelpers.getType(x.getArguments().get(n - 1)), p.get(n - 1).type, s));
            if (spread) at(x, "the array of a varargs call", s);
            for (int i = 0; i < Math.min(n, p.size()); i++) if (!(spread && i == p.size() - 1)) box(p.get(i).type, x.getArguments().get(i));
          }
          return super.visitMethodInvocation(x, v);
        }
      }.scan(t.getBody(), null);
    }
  }

  /** Rules no-syscall-on-a-bounded-path and no-allocation-on-the-hot-path: what the callee does is part of the path. */
  @BugPattern(name = "HotPathLeaves", severity = SeverityLevel.ERROR,
      summary = "A @HotPath method calls code nobody has checked for allocation, locks and system calls. Mark the callee @HotPath, or move the call off the path")
  public static final class Leaves extends Hot {
    private final Set<String> allowed;
    public Leaves() { allowed = Set.of(); }
    @Inject public Leaves(ErrorProneFlags flags) { allowed = new HashSet<>(flags.getListOrEmpty("HotPath:Allow")); }

    @Override public Description matchMethod(MethodTree t, VisitorState s) {
      MethodSymbol m = ASTHelpers.getSymbol(t);
      if (!hot(m)) for (MethodSymbol up : ASTHelpers.findSuperMethods(m, s.getTypes())) if (hot(up)) return report(this, t, "it overrides the @HotPath method of " + up.owner.name + " without the mark");
      if ((m.flags() & Flags.SYNCHRONIZED) != 0 && hot(m)) at(t, "synchronized", s);
      return super.matchMethod(t, s);
    }
    @Override void check(MethodTree t, MethodSymbol m, VisitorState s) {
      new TreeScanner<Void, Void>() {
        @Override public Void visitThrow(ThrowTree x, Void v) { return null; }
        @Override public Void visitClass(ClassTree x, Void v) { return null; }
        @Override public Void visitSynchronized(SynchronizedTree x, Void v) { at(x, "synchronized", s); return super.visitSynchronized(x, v); }
        @Override public Void visitMethodInvocation(MethodInvocationTree x, Void v) {
          MethodSymbol c = ASTHelpers.getSymbol(x);
          if (!hot(c) && !free(c, s) && !allowed.contains(owner(c) + "#" + c.name) && !allowed.contains(owner(c))) at(x, owner(c) + "#" + c.name, s);
          return super.visitMethodInvocation(x, v);
        }
      }.scan(t.getBody(), null);
    }

    private static final Map<String, Set<String>> FREE = Map.ofEntries(
        Map.entry("java.lang.Integer", Set.of("bitCount", "numberOfLeadingZeros", "numberOfTrailingZeros", "reverse", "reverseBytes", "compare", "compareUnsigned", "divideUnsigned", "remainderUnsigned", "rotateLeft", "rotateRight", "highestOneBit", "lowestOneBit", "signum", "sum", "min", "max", "toUnsignedLong", "intValue", "longValue", "hashCode")),
        Map.entry("java.lang.Long", Set.of("bitCount", "numberOfLeadingZeros", "numberOfTrailingZeros", "reverse", "reverseBytes", "compare", "compareUnsigned", "divideUnsigned", "remainderUnsigned", "rotateLeft", "rotateRight", "highestOneBit", "lowestOneBit", "signum", "sum", "min", "max", "intValue", "longValue", "hashCode")),
        Map.entry("java.lang.Double", Set.of("doubleToRawLongBits", "longBitsToDouble", "compare", "isNaN", "isFinite", "isInfinite", "doubleValue", "min", "max", "sum")),
        Map.entry("java.lang.Float", Set.of("floatToRawIntBits", "intBitsToFloat", "compare", "isNaN", "isFinite", "floatValue", "min", "max", "sum")),
        Map.entry("java.lang.String", Set.of("length", "charAt", "isEmpty", "equals", "hashCode")),
        Map.entry("java.lang.CharSequence", Set.of("length", "charAt", "isEmpty")),
        Map.entry("java.lang.System", Set.of("nanoTime", "arraycopy")),
        Map.entry("java.lang.Thread", Set.of("onSpinWait", "currentThread")),
        Map.entry("java.lang.Object", Set.of("getClass")),
        Map.entry("java.lang.Enum", Set.of("ordinal", "equals", "hashCode", "compareTo")),
        Map.entry("java.util.Objects", Set.of("checkIndex", "checkFromIndexSize", "checkFromToIndex")));
    private static final Set<String> RETRY = Set.of("updateAndGet", "getAndUpdate", "accumulateAndGet", "getAndAccumulate");

    private static boolean free(MethodSymbol c, VisitorState s) {
      String o = owner(c), n = c.name.toString();
      if (c.owner instanceof ClassSymbol k && k.isRecord() && c.params().isEmpty() && k.getRecordComponents().stream().anyMatch(r -> r.name.equals(c.name))) return true;
      if (o.equals("java.lang.Math") || o.equals("java.lang.StrictMath")) return true;
      if (o.equals("java.lang.invoke.VarHandle")) return true;
      if (o.startsWith("java.util.concurrent.atomic.Atomic")) return !RETRY.contains(n) && !n.equals("toString") && !n.startsWith("new");
      if (isA(c.owner.type, "java.nio.Buffer", s)) return n.startsWith("get") || n.startsWith("put") || Set.of("position", "limit", "capacity", "remaining", "hasRemaining", "clear", "flip", "rewind", "mark", "reset").contains(n);
      if (o.equals("java.lang.foreign.MemorySegment")) return n.equals("get") || n.equals("set") || n.equals("getAtIndex") || n.equals("setAtIndex") || n.equals("byteSize");
      return FREE.getOrDefault(o, Set.of()).contains(n);
    }
  }

  /** Rule no-retry-loop-on-a-contended-path. */
  @BugPattern(name = "HotPathRetries", severity = SeverityLevel.ERROR,
      summary = "A @HotPath method goes round until its compare-and-set wins: nothing bounds the number of attempts. Use one getAndAdd or getAndSet, or bound the loop")
  public static final class Retries extends Hot {
    @Override void check(MethodTree t, MethodSymbol m, VisitorState s) {
      new TreeScanner<Void, Void>() {
        void loop(Tree x) { if (anyCall(x, false, Retries::cas)) at(x, "a compare-and-set in a loop", s); }
        @Override public Void visitWhileLoop(WhileLoopTree x, Void v) { loop(x); return super.visitWhileLoop(x, v); }
        @Override public Void visitDoWhileLoop(DoWhileLoopTree x, Void v) { loop(x); return super.visitDoWhileLoop(x, v); }
        @Override public Void visitForLoop(ForLoopTree x, Void v) { if (x.getCondition() == null || cas(x.getCondition())) loop(x); return super.visitForLoop(x, v); }
        @Override public Void visitMethodInvocation(MethodInvocationTree x, Void v) {
          MethodSymbol c = ASTHelpers.getSymbol(x);
          if (owner(c).startsWith("java.util.concurrent.atomic.") && Leaves.RETRY.contains(c.name.toString())) at(x, c.name + " retries inside", s);
          return super.visitMethodInvocation(x, v);
        }
      }.scan(t.getBody(), null);
    }
    private static boolean cas(Tree x) { return anyCall(x, false, Retries::cas); }
    private static boolean cas(MethodSymbol c) {
      String n = c.name.toString();
      return n.startsWith("compareAndSet") || n.startsWith("weakCompareAndSet") || n.startsWith("compareAndExchange");
    }
  }
}
