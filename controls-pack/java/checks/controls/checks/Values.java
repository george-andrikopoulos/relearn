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
import com.sun.tools.javac.code.Flags;
import com.sun.tools.javac.code.Symbol;
import com.sun.tools.javac.code.Symbol.ClassSymbol;
import com.sun.tools.javac.code.Symbol.MethodSymbol;
import com.sun.tools.javac.code.Symbol.VarSymbol;
import com.sun.tools.javac.code.Type;
import com.sun.tools.javac.code.TypeTag;
import java.util.*;
import javax.lang.model.element.ElementKind;

/** Equality, identity, views, closed sets, serialization, catches and inheritance. */
public final class Values {
  private Values() {}

  /** JDK types whose hashCode follows contents that can change. Arrays are ArrayRecordComponent's. */
  static boolean mutableContents(Type t, VisitorState s) {
    if (t == null) return false;
    if (t.hasTag(TypeTag.ARRAY)) return true;
    if (t.tsym.packge().getQualifiedName().toString().startsWith("com.google.common.collect") && t.tsym.name.toString().startsWith("Immutable")) return false;
    for (String n : List.of("java.util.Collection", "java.util.Map", "java.util.Date", "java.util.Calendar", "java.util.BitSet", "java.nio.Buffer")) if (isA(t, n, s)) return true;
    return false;
  }

  /** True if every assignment of field in this file is a copy that nobody else holds. */
  static boolean alwaysCopied(VarSymbol field, VisitorState s) {
    int[] seen = new int[2];
    new TreeScanner<Void, Void>() {
      void value(ExpressionTree e) { if (e != null) { seen[0]++; if (isCopy(e, s)) seen[1]++; } }
      @Override public Void visitVariable(VariableTree t, Void v) { if (field.equals(ASTHelpers.getSymbol(t))) value(t.getInitializer()); return super.visitVariable(t, v); }
      @Override public Void visitAssignment(AssignmentTree t, Void v) {
        Symbol to = ASTHelpers.getSymbol(t.getVariable());
        // In a compact constructor the parameter stands for the field.
        boolean component = to instanceof VarSymbol p && p.getKind() == ElementKind.PARAMETER && p.name.equals(field.name) && p.owner.owner.equals(field.owner);
        if (field.equals(to) || component) value(t.getExpression());
        return super.visitAssignment(t, v);
      }
    }.scan(s.getPath().getCompilationUnit(), null);
    return seen[0] > 0 && seen[0] == seen[1];
  }

  static boolean isCopy(ExpressionTree e, VisitorState s) {
    e = ASTHelpers.stripParentheses(e);
    if (e instanceof ConditionalExpressionTree c) return isCopy(c.getTrueExpression(), s) && isCopy(c.getFalseExpression(), s);
    if (e.getKind() == Tree.Kind.NULL_LITERAL) return true;
    if (!(e instanceof MethodInvocationTree m)) return false;
    MethodSymbol sym = ASTHelpers.getSymbol(m);
    String o = owner(sym), n = sym.name.toString();
    return Set.of("java.util.List", "java.util.Set", "java.util.Map").contains(o) && (n.equals("copyOf") || n.equals("of") || n.equals("ofEntries"))
        || o.equals("java.util.Collections") && (n.startsWith("empty") || n.startsWith("singleton"))
        || n.equals("clone") || o.equals("java.util.Arrays") && n.startsWith("copyOf")
        || o.equals("java.util.stream.Stream") && n.equals("toList");
  }

  /** Rule a-case-change-names-its-locale: a case change, a format, printf, and a method reference to one, which the stock checks pass over. */
  @BugPattern(name = "LocaleLeftOut", severity = SeverityLevel.ERROR,
      summary = "This text follows the locale of the computer it runs on. Give Locale.ROOT for a program, the user's locale for a person")
  public static final class LocaleLeftOut extends BugChecker implements BugChecker.MemberReferenceTreeMatcher, BugChecker.MethodInvocationTreeMatcher {
    @Override public Description matchMemberReference(MemberReferenceTree t, VisitorState s) {
      MethodSymbol m = ASTHelpers.getSymbol(t);
      return m != null && follows(m, s) && !takesLocale(m, s) ? describeMatch(t) : Description.NO_MATCH;
    }
    @Override public Description matchMethodInvocation(MethodInvocationTree t, VisitorState s) {
      MethodSymbol m = ASTHelpers.getSymbol(t);
      if (!follows(m, s) || takesLocale(m, s) ) return Description.NO_MATCH;
      if (m.name.toString().endsWith("Case")) return describeMatch(t);
      ExpressionTree format = m.isStatic() || !owner(m).equals("java.lang.String") ? t.getArguments().get(0) : ASTHelpers.getReceiver(t);
      Object text = format == null ? null : ASTHelpers.constValue(format);
      // %s, %n, %c, %b and %x in lower case are the same everywhere.
      return text instanceof String f && !java.util.regex.Pattern.compile("%[^%a-zA-Z]*[deEfgGtTSC]").matcher(f).find() ? Description.NO_MATCH : describeMatch(t);
    }
    private static boolean follows(MethodSymbol m, VisitorState s) {
      String n = m.name.toString();
      return owner(m).equals("java.lang.String") && Set.of("toLowerCase", "toUpperCase", "format", "formatted").contains(n)
          || Set.of("printf", "format").contains(n) && (isA(m.owner.type, "java.io.PrintStream", s) || isA(m.owner.type, "java.io.PrintWriter", s));
    }
    private static boolean takesLocale(MethodSymbol m, VisitorState s) { return !m.params().isEmpty() && isExactly(m.params().get(0).type, "java.util.Locale", s); }
  }

  /** Rule equality-is-one-contract. */
  @BugPattern(name = "MutableKey", severity = SeverityLevel.ERROR,
      summary = "hashCode reads something that can change, so an object in a HashSet or HashMap can no longer be found")
  public static final class MutableKey extends BugChecker implements BugChecker.ClassTreeMatcher {
    @Override public Description matchClass(ClassTree t, VisitorState s) {
      ClassSymbol c = ASTHelpers.getSymbol(t);
      if (c.isRecord()) {
        for (Tree m : t.getMembers()) {
          if (m instanceof MethodTree h && h.getName().contentEquals("hashCode") && h.getParameters().isEmpty()) return Description.NO_MATCH;
        }
        for (Tree m : t.getMembers()) {
          if (m instanceof VariableTree v && ASTHelpers.getSymbol(v) instanceof VarSymbol f && !f.isStatic() && !f.type.hasTag(TypeTag.ARRAY) && mutableContents(f.type, s) && !alwaysCopied(f, s)) {
            return report(this, t, "component " + f.name + " is stored as it came. Copy it in the compact constructor");
          }
        }
        return Description.NO_MATCH;
      }
      Map<MethodSymbol, MethodTree> own = new HashMap<>();
      MethodTree hash = null;
      for (Tree m : t.getMembers()) if (m instanceof MethodTree x && x.getBody() != null) {
        own.put(ASTHelpers.getSymbol(x), x);
        if (x.getName().contentEquals("hashCode") && x.getParameters().isEmpty()) hash = x;
      }
      // A collection is its contents: the interface asks for this hashCode.
      if (hash == null || mutableContents(c.type, s)) return Description.NO_MATCH;
      Deque<MethodTree> todo = new ArrayDeque<>(List.of(hash));
      Set<MethodTree> done = new HashSet<>();
      VarSymbol[] bad = new VarSymbol[1];
      while (!todo.isEmpty() && bad[0] == null) {
        MethodTree m = todo.poll();
        if (!done.add(m)) continue;
        boolean[] assigns = new boolean[1];
        new TreeScanner<Void, Void>() {
          void field(Tree x) {
            if (ASTHelpers.getSymbol(x) instanceof VarSymbol f && f.getKind() == ElementKind.FIELD && f.owner.equals(c) && !f.isStatic() && !f.name.contentEquals("this") && !f.name.contentEquals("super")) {
              boolean changes = (f.flags() & Flags.FINAL) == 0 ? !isCache(f, hashNames(f)) && assignedOutsideConstructor(f, s) : mutableContents(f.type, s) && !alwaysCopied(f, s);
              if (changes) bad[0] = f;
            }
          }
          @Override public Void visitIdentifier(IdentifierTree x, Void v) { field(x); return null; }
          @Override public Void visitMemberSelect(MemberSelectTree x, Void v) { if (x.getExpression().toString().equals("this")) field(x); return super.visitMemberSelect(x, v); }
          @Override public Void visitMethodInvocation(MethodInvocationTree x, Void v) {
            ExpressionTree on = ASTHelpers.getReceiver(x);
            MethodSymbol call = ASTHelpers.getSymbol(x);
            if ((on == null || on.toString().equals("this")) && own.containsKey(call)) todo.add(own.get(call));
            return super.visitMethodInvocation(x, v);
          }
        }.scan(m.getBody(), null);
      }
      return bad[0] == null ? Description.NO_MATCH : report(this, hash, "field " + bad[0].name);
    }
    /** The field hashCode keeps its own answer in, as String does. */
    private static boolean isCache(VarSymbol f, boolean named) { return named && f.type.isPrimitive() || (f.flags() & Flags.TRANSIENT) != 0; }
    private static boolean hashNames(VarSymbol f) { return f.name.toString().toLowerCase(Locale.ROOT).contains("hash"); }
    /** A field that only a constructor writes is final in all but name; a non-private one anybody can write. */
    private static boolean assignedOutsideConstructor(VarSymbol f, VisitorState s) {
      if ((f.flags() & Flags.PRIVATE) == 0) return true;
      boolean[] r = new boolean[1];
      new TreeScanner<Void, Void>() {
        MethodTree in;
        @Override public Void visitMethod(MethodTree t, Void v) { MethodTree old = in; in = t; super.visitMethod(t, v); in = old; return null; }
        void write(ExpressionTree to) {
          if (f.equals(ASTHelpers.getSymbol(to)) && !(in != null && ASTHelpers.getSymbol(in).isConstructor() && !(to instanceof MemberSelectTree m && !m.getExpression().toString().equals("this")))) r[0] = true;
        }
        @Override public Void visitAssignment(AssignmentTree t, Void v) { write(t.getVariable()); return super.visitAssignment(t, v); }
        @Override public Void visitCompoundAssignment(CompoundAssignmentTree t, Void v) { write(t.getVariable()); return super.visitCompoundAssignment(t, v); }
        @Override public Void visitUnary(UnaryTree t, Void v) { if (t.getKind().name().endsWith("CREMENT")) write(t.getExpression()); return super.visitUnary(t, v); }
      }.scan(s.getPath().getCompilationUnit(), null);
      return r[0];
    }
  }

  private static final Set<String> ADDS = Set.of("add", "addAll", "remove", "removeAll", "removeIf", "retainAll", "clear", "addFirst", "addLast", "removeFirst", "removeLast");
  private static final Set<String> WRITES = Set.of("set", "sort", "replaceAll", "put", "putAll", "putIfAbsent", "merge", "compute", "computeIfAbsent", "computeIfPresent", "replace");

  /** 0: free to change. 1: fixed size, set works. 2: no write at all. */
  static int frozen(ExpressionTree e, VisitorState s) {
    e = ASTHelpers.stripParentheses(e);
    if (!(e instanceof MethodInvocationTree m)) return 0;
    MethodSymbol sym = ASTHelpers.getSymbol(m);
    String o = owner(sym), n = sym.name.toString();
    if (o.equals("java.util.Arrays") && n.equals("asList")) return 1;
    if (Set.of("java.util.List", "java.util.Set", "java.util.Map").contains(o) && Set.of("of", "copyOf", "ofEntries").contains(n)) return 2;
    if (o.equals("java.util.Collections") && (n.startsWith("unmodifiable") || n.startsWith("empty") || n.startsWith("singleton") || n.equals("nCopies"))) return 2;
    if (o.equals("java.util.stream.Stream") && n.equals("toList")) return 2;
    return 0;
  }

  /** Rule a-view-is-not-a-copy. */
  @BugPattern(name = "FixedCollectionChanged", severity = SeverityLevel.ERROR,
      summary = "This collection has a fixed size or refuses every write: the call throws UnsupportedOperationException")
  public static final class FixedCollectionChanged extends BugChecker implements BugChecker.MethodInvocationTreeMatcher {
    @Override public Description matchMethodInvocation(MethodInvocationTree t, VisitorState s) {
      MethodSymbol m = ASTHelpers.getSymbol(t);
      String n = m.name.toString();
      ExpressionTree on = ASTHelpers.getReceiver(t);
      if (on == null || !(ADDS.contains(n) || WRITES.contains(n)) || !(isA(m.owner.type, "java.util.Collection", s) || isA(m.owner.type, "java.util.Map", s))) return Description.NO_MATCH;
      ExpressionTree from = on instanceof MethodInvocationTree ? on : onlyValueOf(on, s);
      int f = from == null ? 0 : frozen(from, s);
      return f == 2 || f == 1 && ADDS.contains(n) ? describeMatch(t) : Description.NO_MATCH;
    }
  }

  /** Rule a-view-is-not-a-copy: a window onto somebody else's data that outlives the statement. */
  @BugPattern(name = "ViewKept", severity = SeverityLevel.ERROR,
      summary = "This field keeps a view of data that somebody else can change. Keep a copy: List.copyOf, Set.copyOf, Map.copyOf")
  public static final class ViewKept extends BugChecker implements BugChecker.AssignmentTreeMatcher, BugChecker.VariableTreeMatcher {
    @Override public Description matchAssignment(AssignmentTree t, VisitorState s) { return ASTHelpers.getSymbol(t.getVariable()) instanceof VarSymbol f && f.getKind() == ElementKind.FIELD ? check(t.getExpression(), s) : Description.NO_MATCH; }
    @Override public Description matchVariable(VariableTree t, VisitorState s) { return ASTHelpers.getSymbol(t).getKind() == ElementKind.FIELD && t.getInitializer() != null ? check(t.getInitializer(), s) : Description.NO_MATCH; }
    private Description check(ExpressionTree e, VisitorState s) {
      e = ASTHelpers.stripParentheses(e);
      if (!(e instanceof MethodInvocationTree m)) return Description.NO_MATCH;
      MethodSymbol sym = ASTHelpers.getSymbol(m);
      String o = owner(sym), n = sym.name.toString();
      ExpressionTree behind = null;
      if (o.equals("java.util.Collections") && n.startsWith("unmodifiable") || o.equals("java.util.Arrays") && n.equals("asList") && m.getArguments().size() == 1 && ASTHelpers.getType(m.getArguments().get(0)).hasTag(TypeTag.ARRAY)) behind = m.getArguments().get(0);
      else if (n.equals("subList") && isA(sym.owner.type, "java.util.List", s) || Set.of("keySet", "values", "entrySet").contains(n) && isA(sym.owner.type, "java.util.Map", s)) behind = ASTHelpers.getReceiver(m);
      if (behind == null) return Description.NO_MATCH;
      // Only a parameter is certainly somebody else's: a local was made here, and a field of one's own is a choice.
      return ASTHelpers.getSymbol(ASTHelpers.stripParentheses(behind)) instanceof VarSymbol v && v.getKind() == ElementKind.PARAMETER ? describeMatch(e) : Description.NO_MATCH;
    }
  }

  static boolean closed(Type ty) {
    return ty != null && ty.tsym instanceof ClassSymbol c && ((c.flags() & Flags.ENUM) != 0 || c.isSealed());
  }

  /** Rule seal-the-alternatives. A default that throws is loud, and is not reported. */
  @BugPattern(name = "DefaultOverClosedSet", severity = SeverityLevel.ERROR,
      summary = "This default answers for tomorrow's case today. Name the remaining cases, and the compiler asks when one is added")
  public static final class DefaultOverClosedSet extends BugChecker implements BugChecker.SwitchTreeMatcher, BugChecker.SwitchExpressionTreeMatcher {
    @Override public Description matchSwitch(SwitchTree t, VisitorState s) { return check(t, t.getExpression(), t.getCases()); }
    @Override public Description matchSwitchExpression(SwitchExpressionTree t, VisitorState s) { return check(t, t.getExpression(), t.getCases()); }
    private Description check(Tree t, ExpressionTree sel, List<? extends CaseTree> cases) {
      if (!closed(ASTHelpers.getType(sel))) return Description.NO_MATCH;
      for (CaseTree c : cases) if (c.getLabels().stream().anyMatch(DefaultCaseLabelTree.class::isInstance)) {
        Tree last = c.getBody() != null ? c.getBody() : c.getStatements() == null || c.getStatements().isEmpty() ? null : c.getStatements().get(c.getStatements().size() - 1);
        if (last instanceof BlockTree b && !b.getStatements().isEmpty()) last = b.getStatements().get(b.getStatements().size() - 1);
        return last instanceof ThrowTree ? Description.NO_MATCH : describeMatch(c);
      }
      return Description.NO_MATCH;
    }
  }

  /** Rule seal-the-alternatives: if (x instanceof A) .. else if (x instanceof B) over a sealed type is a switch nobody checks. */
  @BugPattern(name = "InstanceofChainOverSealed", severity = SeverityLevel.ERROR,
      summary = "An if chain over a sealed type goes on silently when a case is added. Use a switch without default")
  public static final class InstanceofChainOverSealed extends BugChecker implements BugChecker.IfTreeMatcher {
    @Override public Description matchIf(IfTree t, VisitorState s) {
      if (s.getPath().getParentPath().getLeaf() instanceof IfTree) return Description.NO_MATCH;
      Symbol on = null;
      int n = 0;
      for (StatementTree x = t; x instanceof IfTree i; x = i.getElseStatement()) {
        if (!(ASTHelpers.stripParentheses(i.getCondition()) instanceof InstanceOfTree q) || !(ASTHelpers.getType(q.getExpression()) instanceof Type ty && ty.tsym instanceof ClassSymbol c && c.isSealed())) return Description.NO_MATCH;
        Symbol v = ASTHelpers.getSymbol(q.getExpression());
        if (v == null || on != null && !on.equals(v)) return Description.NO_MATCH;
        on = v;
        n++;
      }
      return n >= 2 ? describeMatch(t) : Description.NO_MATCH;
    }
  }

  /** Rule seal-the-alternatives: the shape it replaces. Needs @Nullable on the columns, so NullAway makes them visible. */
  @BugPattern(name = "TypeTagWithNullableFields", severity = SeverityLevel.ERROR,
      summary = "A tag and a bag of nullable fields: each case uses some of them. Make a sealed interface with one record for each case")
  public static final class TypeTagWithNullableFields extends BugChecker implements BugChecker.ClassTreeMatcher {
    @Override public Description matchClass(ClassTree t, VisitorState s) {
      int nullable = 0;
      int tags = 0;
      for (Tree m : t.getMembers()) if (m instanceof VariableTree && ASTHelpers.getSymbol(m) instanceof VarSymbol f && !f.isStatic()) {
        String n = f.name.toString().toLowerCase(Locale.ROOT);
        if ((f.type.tsym.flags() & Flags.ENUM) != 0 && (f.flags() & Flags.FINAL) != 0 && (n.endsWith("type") || n.endsWith("kind") || n.endsWith("tag"))) tags++;
        if (hasAnnotation(f, "Nullable") || f.type.getAnnotationMirrors().stream().anyMatch(a -> a.type.tsym.name.contentEquals("Nullable"))) nullable++;
      }
      return tags == 1 && nullable >= 2 ? describeMatch(t) : Description.NO_MATCH;
    }
  }

  /** Rule serializable-is-a-second-constructor. */
  @BugPattern(name = "SerializableClass", severity = SeverityLevel.ERROR,
      summary = "A byte stream builds this object without its constructor. Make it a record, or give it a format of its own")
  public static final class SerializableClass extends BugChecker implements BugChecker.ClassTreeMatcher {
    @Override public Description matchClass(ClassTree t, VisitorState s) {
      ClassSymbol c = ASTHelpers.getSymbol(t);
      if (c.isRecord() || c.isEnum() || c.isAnonymous() || c.getKind() == ElementKind.ANNOTATION_TYPE || !isA(c.type, "java.io.Serializable", s)) return Description.NO_MATCH;
      boolean named = t.getImplementsClause().stream().anyMatch(i -> isA(ASTHelpers.getType(i), "java.io.Serializable", s));
      if (named) return describeMatch(t);
      Type up = c.getSuperclass();
      // An exception is Serializable by birth, and so is a class that extends a collection or Number.
      return up != null && up.tsym != null && isA(up, "java.io.Serializable", s) && !isA(up, "java.lang.Throwable", s) && !c.isInterface()
          ? report(this, t, "it inherits Serializable from " + up.tsym.name) : Description.NO_MATCH;
    }
  }

  /** Rule exceptions-name-what-failed. */
  @BugPattern(name = "CatchesEverything", severity = SeverityLevel.ERROR,
      summary = "This catch also takes the failures nobody thought of. Catch the type you can answer, or suppress this with the reason at the edge of a thread or a request")
  public static final class CatchesEverything extends BugChecker implements BugChecker.CatchTreeMatcher {
    @Override public Description matchCatch(CatchTree t, VisitorState s) {
      boolean wide = caught(t).stream().anyMatch(x -> isExactly(x, "java.lang.Exception", s) || isExactly(x, "java.lang.Throwable", s) || isExactly(x, "java.lang.RuntimeException", s) || isExactly(x, "java.lang.Error", s));
      if (!wide) return Description.NO_MATCH;
      // catch (Throwable e) { undo(); throw e; } takes nothing: the failure goes on as it was.
      List<? extends StatementTree> l = t.getBlock().getStatements();
      Symbol e = ASTHelpers.getSymbol(t.getParameter());
      if (!l.isEmpty() && l.get(l.size() - 1) instanceof ThrowTree x && e.equals(ASTHelpers.getSymbol(x.getExpression()))) return Description.NO_MATCH;
      return describeMatch(t);
    }
  }

  /** Rule exceptions-name-what-failed: throws Exception in a signature. */
  @BugPattern(name = "ThrowsEverything", severity = SeverityLevel.ERROR, summary = "throws Exception tells the caller nothing it can answer. Name the types")
  public static final class ThrowsEverything extends BugChecker implements BugChecker.MethodTreeMatcher {
    @Override public Description matchMethod(MethodTree t, VisitorState s) {
      MethodSymbol m = ASTHelpers.getSymbol(t);
      if (t.getThrows().stream().map(ASTHelpers::getType).noneMatch(x -> isExactly(x, "java.lang.Exception", s) || isExactly(x, "java.lang.Throwable", s))) return Description.NO_MATCH;
      if (m.name.contentEquals("main") || !ASTHelpers.findSuperMethods(m, s.getTypes()).isEmpty()) return Description.NO_MATCH;
      // A test method and a callback type have no caller of ours to tell.
      if (m.getAnnotationMirrors().stream().anyMatch(a -> a.type.tsym.packge().getQualifiedName().toString().matches("org\\.(junit|testng).*|net\\.jqwik.*|org\\.openjdk\\.jmh.*"))) return Description.NO_MATCH;
      return describeMatch(t);
    }
  }

  /** Rule design-for-inheritance-or-forbid-it. */
  @BugPattern(name = "ClassLeftOpen", severity = SeverityLevel.ERROR,
      summary = "Anybody can extend this class, and nobody has said how. Make it final or sealed, or write @DesignedForExtension(selfUse = ..)")
  public static final class ClassLeftOpen extends BugChecker implements BugChecker.ClassTreeMatcher {
    @Override public Description matchClass(ClassTree t, VisitorState s) {
      ClassSymbol c = ASTHelpers.getSymbol(t);
      if (c.getKind() != ElementKind.CLASS || c.isAnonymous() || (c.flags() & Flags.PRIVATE) != 0 || c.owner.getKind() != ElementKind.CLASS && c.owner.getKind() != ElementKind.INTERFACE && c.owner.getKind() != ElementKind.PACKAGE || (c.flags() & Flags.FINAL) != 0 || c.isSealed()) return Description.NO_MATCH;
      if ((c.flags() & Flags.NON_SEALED) == 0 && onlyPrivateConstructors(c)) return Description.NO_MATCH;
      return hasAnnotation(c, "DesignedForExtension") ? Description.NO_MATCH : describeMatch(t);
    }
    private static boolean onlyPrivateConstructors(ClassSymbol c) {
      boolean all = true, any = false;
      for (Symbol m : c.members().getSymbols(Symbol::isConstructor)) { any = true; all &= (m.flags() & Flags.PRIVATE) != 0; }
      return any && all;
    }
  }
}
