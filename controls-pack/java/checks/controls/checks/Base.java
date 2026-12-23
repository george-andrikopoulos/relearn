package controls.checks;

import com.google.errorprone.VisitorState;
import com.google.errorprone.bugpatterns.BugChecker;
import com.google.errorprone.matchers.Description;
import com.google.errorprone.util.ASTHelpers;
import com.sun.source.tree.*;
import com.sun.source.util.TreePath;
import com.sun.source.util.TreeScanner;
import com.sun.tools.javac.code.Symbol;
import com.sun.tools.javac.code.Symbol.ClassSymbol;
import com.sun.tools.javac.code.Symbol.MethodSymbol;
import com.sun.tools.javac.code.Type;
import java.util.*;
import java.util.function.BiConsumer;
import java.util.function.Predicate;

/** Small helpers the checks share. */
final class Base {
  private Base() {}

  static boolean isA(Type t, String name, VisitorState s) {
    Type want = s.getTypeFromString(name);
    return t != null && want != null && ASTHelpers.isSubtype(t, want, s);
  }

  static boolean isExactly(Type t, String name, VisitorState s) {
    Type want = s.getTypeFromString(name);
    return t != null && want != null && ASTHelpers.isSameType(t, want, s);
  }

  static String owner(MethodSymbol m) {
    return m.owner.getQualifiedName().toString();
  }

  /** True where m, or a method it overrides, is declared as owner.name for one of the names. */
  static boolean declared(MethodSymbol m, String owner, Set<String> names, VisitorState s) {
    return m != null && names.contains(m.name.toString()) && isA(m.owner.type, owner, s);
  }

  static List<Type> caught(CatchTree t) {
    Tree type = t.getParameter().getType();
    if (type instanceof UnionTypeTree u) {
      return u.getTypeAlternatives().stream().map(ASTHelpers::getType).toList();
    }
    Type one = ASTHelpers.getType(type);
    return one == null ? List.of() : List.of(one);
  }

  /** Every call below root. With lambdas=false the body of a nested lambda or class is not entered. */
  static void calls(Tree root, boolean lambdas, BiConsumer<MethodSymbol, ExpressionTree> seen) {
    if (root == null) return;
    new TreeScanner<Void, Void>() {
      @Override public Void visitMethodInvocation(MethodInvocationTree t, Void v) {
        MethodSymbol m = ASTHelpers.getSymbol(t);
        if (m != null) seen.accept(m, t);
        return super.visitMethodInvocation(t, v);
      }
      @Override public Void visitMemberReference(MemberReferenceTree t, Void v) {
        MethodSymbol m = ASTHelpers.getSymbol(t);
        if (m != null) seen.accept(m, t);
        return super.visitMemberReference(t, v);
      }
      @Override public Void visitLambdaExpression(LambdaExpressionTree t, Void v) {
        return lambdas || t == root ? super.visitLambdaExpression(t, v) : null;
      }
      @Override public Void visitClass(ClassTree t, Void v) {
        return lambdas || t == root ? super.visitClass(t, v) : null;
      }
    }.scan(root, null);
  }

  static boolean anyCall(Tree root, boolean lambdas, Predicate<MethodSymbol> p) {
    boolean[] r = new boolean[1];
    calls(root, lambdas, (m, t) -> r[0] |= p.test(m));
    return r[0];
  }

  /** The body the code at path runs in: a lambda or a method, whichever is nearer. */
  static Tree enclosingBody(TreePath p) {
    for (TreePath q = p.getParentPath(); q != null; q = q.getParentPath()) {
      if (q.getLeaf() instanceof LambdaExpressionTree l) return l.getBody();
      if (q.getLeaf() instanceof MethodTree m) return m.getBody();
      if (q.getLeaf() instanceof ClassTree) return null;
    }
    return null;
  }

  static MethodTree enclosingMethod(TreePath p) {
    for (TreePath q = p; q != null; q = q.getParentPath()) {
      if (q.getLeaf() instanceof MethodTree m) return m;
      if (q.getLeaf() instanceof ClassTree) return null;
    }
    return null;
  }

  /** The nearest loop around path in the same method or lambda, or null. */
  static Tree enclosingLoop(TreePath p) {
    for (TreePath q = p.getParentPath(); q != null; q = q.getParentPath()) {
      Tree t = q.getLeaf();
      if (t instanceof WhileLoopTree || t instanceof DoWhileLoopTree || t instanceof ForLoopTree || t instanceof EnhancedForLoopTree) return t;
      if (t instanceof LambdaExpressionTree || t instanceof MethodTree || t instanceof ClassTree) return null;
    }
    return null;
  }

  /** The bodies of the methods this compilation unit declares, by symbol. */
  static Map<MethodSymbol, MethodTree> methodsOf(VisitorState s) {
    Map<MethodSymbol, MethodTree> r = new HashMap<>();
    new TreeScanner<Void, Void>() {
      @Override public Void visitMethod(MethodTree t, Void v) {
        MethodSymbol m = ASTHelpers.getSymbol(t);
        if (m != null && t.getBody() != null) r.put(m, t);
        return super.visitMethod(t, v);
      }
    }.scan(s.getPath().getCompilationUnit(), null);
    return r;
  }

  /** The initializer of a local variable or field declared in this file and assigned nowhere else, or null. */
  static ExpressionTree onlyValueOf(ExpressionTree e, VisitorState s) {
    e = ASTHelpers.stripParentheses(e);
    Symbol sym = ASTHelpers.getSymbol(e);
    if (!(sym instanceof Symbol.VarSymbol) || !ASTHelpers.isConsideredFinal(sym)) return null;
    ExpressionTree[] r = new ExpressionTree[1];
    Tree root = sym.owner instanceof MethodSymbol ? body(s) : s.getPath().getCompilationUnit();
    new TreeScanner<Void, Void>() {
      @Override public Void visitVariable(VariableTree t, Void v) {
        if (sym.equals(ASTHelpers.getSymbol(t))) r[0] = t.getInitializer();
        return super.visitVariable(t, v);
      }
      @Override public Void visitAssignment(AssignmentTree t, Void v) {
        if (sym.equals(ASTHelpers.getSymbol(t.getVariable()))) r[0] = t.getExpression();
        return super.visitAssignment(t, v);
      }
    }.scan(root, null);
    return r[0];
  }

  private static Tree body(VisitorState s) {
    MethodTree m = enclosingMethod(s.getPath());
    return m != null ? m : s.getPath().getCompilationUnit();
  }

  static boolean hasAnnotation(Symbol sym, String simple) {
    return sym != null && sym.getAnnotationMirrors().stream().anyMatch(a -> a.type.tsym.name.contentEquals(simple));
  }

  static boolean inTestCode(VisitorState s) {
    String p = s.getPath().getCompilationUnit().getSourceFile().toUri().getPath();
    return p != null && (p.contains("/src/test/") || p.contains("/src/testFixtures/") || p.contains("/jmh/"));
  }

  static ClassSymbol enclosingClass(VisitorState s) {
    ClassTree c = s.findEnclosing(ClassTree.class);
    return c == null ? null : ASTHelpers.getSymbol(c);
  }

  static Description report(BugChecker c, Tree t, String more) {
    return c.buildDescription(t).setMessage(c.message() + ": " + more).build();
  }
}
