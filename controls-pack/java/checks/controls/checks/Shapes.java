package controls.checks;

import static controls.checks.Base.*;

import com.google.errorprone.BugPattern;
import com.google.errorprone.BugPattern.SeverityLevel;
import com.google.errorprone.VisitorState;
import com.google.errorprone.bugpatterns.BugChecker;
import com.google.errorprone.matchers.Description;
import com.google.errorprone.util.ASTHelpers;
import com.sun.source.tree.*;
import com.sun.source.util.TreePath;
import com.sun.source.util.TreeScanner;
import com.sun.tools.javac.code.Symbol;
import com.sun.tools.javac.code.Symbol.MethodSymbol;
import com.sun.tools.javac.code.Type;
import com.sun.tools.javac.code.TypeTag;
import java.util.*;

/** Shapes that real bug-fix commits took out and that no check here reported. */
public final class Shapes {
  private Shapes() {}

  /** Rule exceptions-name-what-failed. UnusedException is content once e.getMessage() is read; the stack trace is lost all the same. */
  @BugPattern(name = "CauseDropped", severity = SeverityLevel.ERROR,
      summary = "Only the message of the caught exception goes on, so its type and its stack trace are lost. Pass the exception itself as the cause")
  public static final class CauseDropped extends BugChecker implements BugChecker.ThrowTreeMatcher {
    @Override public Description matchThrow(ThrowTree t, VisitorState s) {
      if (!(ASTHelpers.stripParentheses(t.getExpression()) instanceof NewClassTree made)) return Description.NO_MATCH;
      CatchTree c = catchAround(s.getPath());
      if (c == null) return Description.NO_MATCH;
      Symbol e = ASTHelpers.getSymbol(c.getParameter());
      boolean[] asText = new boolean[1];
      boolean[] whole = new boolean[1];
      for (ExpressionTree a : made.getArguments()) {
        whole[0] |= e.equals(ASTHelpers.getSymbol(a));
        new TreeScanner<Void, Void>() {
          @Override public Void visitMethodInvocation(MethodInvocationTree m, Void v) {
            ExpressionTree on = ASTHelpers.getReceiver(m);
            if (on != null && e.equals(ASTHelpers.getSymbol(on))) {
              String n = ((MemberSelectTree) m.getMethodSelect()).getIdentifier().toString();
              if (Set.of("getMessage", "getLocalizedMessage", "toString").contains(n)) { asText[0] = true; return null; }
            }
            return super.visitMethodInvocation(m, v);
          }
          @Override public Void visitBinary(BinaryTree b, Void v) { // "failed: " + e
            if (e.equals(ASTHelpers.getSymbol(b.getLeftOperand())) || e.equals(ASTHelpers.getSymbol(b.getRightOperand()))) { asText[0] = true; return null; }
            return super.visitBinary(b, v);
          }
          @Override public Void visitIdentifier(IdentifierTree i, Void v) { // handed on in some other way
            whole[0] |= e.equals(ASTHelpers.getSymbol(i));
            return null;
          }
        }.scan(a, null);
      }
      return asText[0] && !whole[0] ? describeMatch(t) : Description.NO_MATCH;
    }

    private static CatchTree catchAround(TreePath p) {
      for (TreePath q = p; q != null; q = q.getParentPath()) {
        if (q.getLeaf() instanceof CatchTree c) return c;
        if (q.getLeaf() instanceof MethodTree || q.getLeaf() instanceof LambdaExpressionTree || q.getLeaf() instanceof ClassTree) return null;
      }
      return null;
    }
  }

  /** Rule close-what-you-open: new Reader(open(), charset), where the constructor throws after open() has succeeded. */
  @BugPattern(name = "ResourceInArgument", severity = SeverityLevel.ERROR,
      summary = "This constructor can throw after its argument has been opened, and then nobody holds the argument. Give each resource its own variable in the try header")
  public static final class ResourceInArgument extends BugChecker implements BugChecker.NewClassTreeMatcher {
    @Override public Description matchNewClass(NewClassTree t, VisitorState s) {
      MethodSymbol ctor = ASTHelpers.getSymbol(t);
      if (ctor == null || !isA(ASTHelpers.getType(t), "java.lang.AutoCloseable", s) || !throwsChecked(ctor, s)) return Description.NO_MATCH;
      for (ExpressionTree a : t.getArguments()) if (opens(ASTHelpers.stripParentheses(a), s)) return describeMatch(a);
      return Description.NO_MATCH;
    }

    private static boolean throwsChecked(MethodSymbol m, VisitorState s) {
      return m.getThrownTypes().stream().anyMatch(x -> isA(x, "java.lang.Exception", s) && !isA(x, "java.lang.RuntimeException", s));
    }

    /** An expression that takes something from the system: it can fail, and it answers a new resource. */
    private static boolean opens(ExpressionTree e, VisitorState s) {
      if (!isA(ASTHelpers.getType(e), "java.lang.AutoCloseable", s)) return false;
      if (e instanceof NewClassTree n) {
        MethodSymbol m = ASTHelpers.getSymbol(n);
        return m != null && throwsChecked(m, s) || n.getArguments().stream().anyMatch(a -> opens(ASTHelpers.stripParentheses(a), s));
      }
      if (e instanceof MethodInvocationTree c) {
        MethodSymbol m = ASTHelpers.getSymbol(c);
        return m != null && throwsChecked(m, s) && !m.getThrownTypes().isEmpty() && !isA(m.owner.type, "java.net.Socket", s);
      }
      return false;
    }
  }

  /** Rule an-int-sum-wraps-without-a-word: end + count > limit. */
  @BugPattern(name = "SumCompared", severity = SeverityLevel.ERROR,
      summary = "This sum can wrap to a negative number before it is compared, and then the check lets it through. Subtract instead: count > limit - end, or add as long")
  public static final class SumCompared extends BugChecker implements BugChecker.BinaryTreeMatcher, BugChecker.VariableTreeMatcher {
    @Override public Description matchBinary(BinaryTree t, VisitorState s) {
      boolean upper = switch (t.getKind()) { case GREATER_THAN, GREATER_THAN_EQUAL -> true; case LESS_THAN, LESS_THAN_EQUAL -> false; default -> { yield false; } };
      if (!Set.of(Tree.Kind.GREATER_THAN, Tree.Kind.GREATER_THAN_EQUAL, Tree.Kind.LESS_THAN, Tree.Kind.LESS_THAN_EQUAL).contains(t.getKind())) return Description.NO_MATCH;
      ExpressionTree sum = upper ? t.getLeftOperand() : t.getRightOperand();
      ExpressionTree other = upper ? t.getRightOperand() : t.getLeftOperand();
      // The guard form: `if (sum > limit) throw|return|x = limit`, or `limit < sum`. A loop bound is not a guard.
      if (!inGuard(s.getPath()) || !isFreeSum(sum) || isFreeSum(other)) return Description.NO_MATCH;
      return describeMatch(sum);
    }

    /** int end = start + length; if (end > size) .. */
    @Override public Description matchVariable(VariableTree t, VisitorState s) {
      if (t.getInitializer() == null || !isFreeSum(t.getInitializer()) || !(s.getPath().getParentPath().getLeaf() instanceof BlockTree b)) return Description.NO_MATCH;
      int at = b.getStatements().indexOf(t);
      if (at + 1 >= b.getStatements().size() || !(b.getStatements().get(at + 1) instanceof IfTree next)) return Description.NO_MATCH;
      Symbol v = ASTHelpers.getSymbol(t);
      return ASTHelpers.stripParentheses(next.getCondition()) instanceof BinaryTree c
              && (c.getKind() == Tree.Kind.GREATER_THAN || c.getKind() == Tree.Kind.GREATER_THAN_EQUAL)
              && v.equals(ASTHelpers.getSymbol(c.getLeftOperand()))
          ? describeMatch(t) : Description.NO_MATCH;
    }

    private static boolean inGuard(TreePath p) {
      TreePath q = p.getParentPath();
      while (q != null && (q.getLeaf() instanceof ParenthesizedTree || q.getLeaf() instanceof BinaryTree b && (b.getKind() == Tree.Kind.CONDITIONAL_OR || b.getKind() == Tree.Kind.CONDITIONAL_AND))) q = q.getParentPath();
      return q != null && q.getLeaf() instanceof IfTree;
    }

    /** An int or long + of two values that are both read at run time, neither of them a small count of this method. */
    private static boolean isFreeSum(ExpressionTree e) {
      if (!(ASTHelpers.stripParentheses(e) instanceof BinaryTree b) || b.getKind() != Tree.Kind.PLUS) return false;
      Type t = ASTHelpers.getType(b);
      if (t == null || t.getTag() != TypeTag.INT) return false;
      return ASTHelpers.constValue(b.getLeftOperand()) == null && ASTHelpers.constValue(b.getRightOperand()) == null;
    }
  }

  /** Rule a-map-function-leaves-the-map-alone: code that somebody else gave runs while the map is being changed. */
  @BugPattern(name = "MapFunctionRunsForeignCode", severity = SeverityLevel.ERROR,
      summary = "This function calls code that was handed in, and nobody here knows whether that code reaches the same map. Call it first, then putIfAbsent, or use OnceMap")
  public static final class MapFunctionRunsForeignCode extends BugChecker implements BugChecker.MethodInvocationTreeMatcher {
    @Override public Description matchMethodInvocation(MethodInvocationTree t, VisitorState s) {
      if (!declared(ASTHelpers.getSymbol(t), "java.util.Map", Set.of("computeIfAbsent", "computeIfPresent", "compute"), s)) return Description.NO_MATCH;
      for (ExpressionTree a : t.getArguments()) {
        if (!(a instanceof LambdaExpressionTree l)) continue;
        Set<Symbol> own = new HashSet<>();
        for (VariableTree p : l.getParameters()) own.add(ASTHelpers.getSymbol(p));
        ExpressionTree[] hit = new ExpressionTree[1];
        calls(l, false, (m, x) -> {
          if (!(x instanceof MethodInvocationTree c)) return;
          ExpressionTree on = ASTHelpers.getReceiver(c);
          Symbol r = on == null ? null : ASTHelpers.getSymbol(on);
          if (r instanceof Symbol.VarSymbol && !own.contains(r) && r.owner instanceof MethodSymbol given && isParameter(r, given) && functional(on, s)) hit[0] = c;
        });
        if (hit[0] != null) return describeMatch(hit[0]);
      }
      return Description.NO_MATCH;
    }

    private static boolean isParameter(Symbol v, MethodSymbol m) { return m.params != null && m.params.contains(v); }

    private static boolean functional(ExpressionTree on, VisitorState s) {
      Type t = ASTHelpers.getType(on);
      return t != null && t.isInterface() && s.getTypes().isFunctionalInterface(t);
    }
  }
}
