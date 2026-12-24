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
import java.util.*;

/** Interrupts, permits, locks, map functions, schedules and queues. */
public final class Threads {
  private Threads() {}

  static final String INTERRUPTED = "java.lang.InterruptedException";

  /** Thread.interrupt(), or a helper that says so, such as interruptCurrentThread() or restoreInterrupt(). */
  static boolean interrupts(MethodSymbol m, VisitorState s) {
    String n = m.name.toString().toLowerCase(Locale.ROOT);
    return declared(m, "java.lang.Thread", Set.of("interrupt"), s) || n.contains("interrupt") && !n.contains("interrupted") && !n.contains("interruptib");
  }

  /** Does the code under root set the flag of the thread it runs on? Another thread's interrupt() is not that. */
  static boolean restores(Tree root, boolean lambdas, VisitorState s) {
    boolean[] r = new boolean[1];
    calls(root, lambdas, (m, t) -> {
      if (!interrupts(m, s)) return;
      Tree on = declared(m, "java.lang.Thread", Set.of("interrupt"), s) && t instanceof MethodInvocationTree x ? ASTHelpers.getReceiver(x) : null;
      String who = on == null ? "this" : on.toString();
      r[0] |= who.equals("this") || who.endsWith("currentThread()") || root.toString().contains(" " + who + " = Thread.currentThread()");
    });
    return r[0];
  }

  /** Rule an-interrupt-is-passed-on. */
  @BugPattern(name = "InterruptForgotten", severity = SeverityLevel.ERROR,
      summary = "An InterruptedException is caught and forgotten: set the flag again, or throw it on")
  public static final class InterruptForgotten extends BugChecker implements BugChecker.CatchTreeMatcher {
    /** These hand the exception to whoever waits for the result, so the caller does learn of it. */
    private static final Set<String> HANDED_ON =
        Set.of("completeExceptionally", "setException", "setFailure", "tryFailure", "onError", "obtrudeException");

    @Override public Description matchCatch(CatchTree t, VisitorState s) {
      if (caught(t).stream().noneMatch(x -> isExactly(x, INTERRUPTED, s))) return Description.NO_MATCH;
      Symbol e = ASTHelpers.getSymbol(t.getParameter());
      boolean[] kept = new boolean[1];
      new TreeScanner<Void, Void>() {
        @Override public Void visitThrow(ThrowTree x, Void v) {
          Type thrown = ASTHelpers.getType(x.getExpression());
          kept[0] |= thrown != null && thrown.tsym.name.toString().contains("Interrupted");
          kept[0] |= e.equals(ASTHelpers.getSymbol(x.getExpression()));
          return super.visitThrow(x, v);
        }
        @Override public Void visitNewClass(NewClassTree x, Void v) { // kept for later: first = new InterruptedIOException(..)
          kept[0] |= x.getIdentifier().toString().contains("Interrupted");
          return super.visitNewClass(x, v);
        }
        @Override public Void visitMethodInvocation(MethodInvocationTree x, Void v) {
          MethodSymbol m = ASTHelpers.getSymbol(x);
          kept[0] |= m != null && HANDED_ON.contains(m.name.toString())
              && x.getArguments().stream().anyMatch(a -> e.equals(ASTHelpers.getSymbol(a)));
          return super.visitMethodInvocation(x, v);
        }
      }.scan(t.getBlock(), null);
      if (kept[0]) return Description.NO_MATCH;
      // Restored here, or remembered in the loop and restored after it.
      Tree body = enclosingBody(s.getPath());
      if (restores(t.getBlock(), true, s) || (body != null && restores(body, false, s))) return Description.NO_MATCH;
      // Thread.run() that ends here has no caller to tell.
      MethodTree m = enclosingMethod(s.getPath());
      if (m != null && m.getName().contentEquals("run") && isA(ASTHelpers.getSymbol(m).owner.type, "java.lang.Thread", s) && enclosingLoop(s.getPath()) == null) return Description.NO_MATCH;
      return describeMatch(t);
    }
  }

  /** Rule an-interrupt-is-passed-on: the flag is set again and the loop goes round. */
  @BugPattern(name = "InterruptSpins", severity = SeverityLevel.ERROR,
      summary = "The flag is set again and the loop goes on: the next blocking call throws at once. Leave the loop, or restore the flag after it")
  public static final class InterruptSpins extends BugChecker implements BugChecker.CatchTreeMatcher {
    @Override public Description matchCatch(CatchTree t, VisitorState s) {
      if (caught(t).stream().noneMatch(x -> isExactly(x, INTERRUPTED, s))) return Description.NO_MATCH;
      Tree loop = enclosingLoop(s.getPath());
      // More than the one call in the block, such as stop() or a flag, may be what ends the loop.
      if (loop == null || t.getBlock().getStatements().size() != 1 || !restores(t.getBlock(), false, s)) return Description.NO_MATCH;
      boolean[] leaves = new boolean[1];
      new TreeScanner<Void, Void>() {
        @Override public Void visitReturn(ReturnTree x, Void v) { leaves[0] = true; return null; }
        @Override public Void visitBreak(BreakTree x, Void v) { leaves[0] = true; return null; }
        @Override public Void visitThrow(ThrowTree x, Void v) { leaves[0] = true; return null; }
      }.scan(t.getBlock(), null);
      boolean asks = anyCall(loop, false, m -> declared(m, "java.lang.Thread", Set.of("isInterrupted", "interrupted"), s));
      if (leaves[0] || asks) return Description.NO_MATCH;
      // Code after the try that always leaves the loop is an exit as well.
      TreePath tryPath = s.getPath().getParentPath();
      if (tryPath.getParentPath().getLeaf() instanceof BlockTree b) {
        int i = b.getStatements().indexOf(tryPath.getLeaf());
        for (StatementTree after : b.getStatements().subList(i + 1, b.getStatements().size())) {
          if (after instanceof ReturnTree || after instanceof BreakTree || after instanceof ThrowTree) return Description.NO_MATCH;
        }
      }
      return describeMatch(t);
    }
  }

  private static final Set<String> TAKE_LOCK = Set.of("lock", "lockInterruptibly", "tryLock");
  private static final Set<String> TAKE_PERMIT = Set.of("acquire", "acquireUninterruptibly", "tryAcquire");

  /** Rule a-permit-is-given-back-once-on-every-path. */
  @BugPattern(name = "ReleaseMayNotRun", severity = SeverityLevel.ERROR,
      summary = "Something between taking this and the finally that gives it back can fail. Take it directly before try { .. } finally { release }")
  public static final class ReleaseMayNotRun extends BugChecker implements BugChecker.MethodInvocationTreeMatcher {
    @Override public Description matchMethodInvocation(MethodInvocationTree t, VisitorState s) {
      MethodSymbol m = ASTHelpers.getSymbol(t);
      boolean lock = declared(m, "java.util.concurrent.locks.Lock", TAKE_LOCK, s);
      if (!lock && !declared(m, "java.util.concurrent.Semaphore", TAKE_PERMIT, s)) return Description.NO_MATCH;
      Symbol what = ASTHelpers.getSymbol(ASTHelpers.getReceiver(t));
      MethodTree method = enclosingMethod(s.getPath());
      Tree body = method == null ? enclosingBody(s.getPath()) : method;
      // No release in this method: a signal, or a wrapper whose caller releases. RawSemaphore holds those.
      if (what == null || body == null || !releases(body, what, lock, s)) return Description.NO_MATCH;
      return guarded(s.getPath(), what, lock, s) ? Description.NO_MATCH : describeMatch(t);
    }

    static boolean releases(Tree in, Symbol what, boolean lock, VisitorState s) {
      boolean[] r = new boolean[1];
      calls(in, true, (m, t) -> {
        boolean gives = lock ? declared(m, "java.util.concurrent.locks.Lock", Set.of("unlock"), s)
            : declared(m, "java.util.concurrent.Semaphore", Set.of("release"), s);
        if (gives && what.equals(ASTHelpers.getSymbol(ASTHelpers.getReceiver(t)))) r[0] = true;
      });
      return r[0];
    }

    /** The statement that runs next once this was taken is a try whose finally gives it back. */
    private static boolean guarded(TreePath take, Symbol what, boolean lock, VisitorState s) {
      // lock() as a statement of the try that unlocks: if lock() fails, unlock() throws too and nothing stays held. A
      // semaphore is different: release() without acquire() gives away a permit nobody took.
      if (lock) for (TreePath up = take; up != null && !(up.getLeaf() instanceof MethodTree) && !(up.getLeaf() instanceof LambdaExpressionTree); up = up.getParentPath()) {
        if (up.getParentPath() != null && up.getParentPath().getLeaf() instanceof TryTree y && y.getBlock() == up.getLeaf() && y.getFinallyBlock() != null && releases(y.getFinallyBlock(), what, true, s)) return true;
      }
      TreePath p = take.getParentPath();
      boolean negated = false;
      while (p.getLeaf() instanceof ExpressionTree e) {
        if (e instanceof UnaryTree u && u.getKind() == Tree.Kind.LOGICAL_COMPLEMENT) negated = !negated;
        p = p.getParentPath();
      }
      if (p.getLeaf() instanceof IfTree i) {
        // Any test but a plain (possibly negated) call joins it to other conditions; the branch rule is the same.
        StatementTree taken = negated ? i.getElseStatement() : i.getThenStatement();
        if (taken != null) return safe(taken, what, lock, s) || (negated && nextIsSafe(p, what, lock, s));
        return nextIsSafe(p, what, lock, s);
      }
      if (p.getLeaf() instanceof WhileLoopTree w) return negated && nextIsSafe(p, what, lock, s) || safe(w.getStatement(), what, lock, s);
      if (p.getLeaf() instanceof ReturnTree) return true;
      if (p.getLeaf() instanceof VariableTree v) {
        // boolean got = s.tryAcquire(..): the release has to stand behind that answer.
        return nextIsSafe(p, what, lock, s) || (nextStatement(p) instanceof IfTree i && (safe(i.getThenStatement(), what, lock, s) || nextIsSafe(nextPath(p), what, lock, s)));
      }
      return p.getLeaf() instanceof StatementTree && nextIsSafe(p, what, lock, s);
    }

    private static TreePath nextPath(TreePath p) {
      StatementTree n = nextStatement(p);
      return n == null ? p : new TreePath(p.getParentPath(), n);
    }

    private static StatementTree nextStatement(TreePath p) {
      List<? extends StatementTree> l = p.getParentPath().getLeaf() instanceof BlockTree b ? b.getStatements()
          : p.getParentPath().getLeaf() instanceof CaseTree c && c.getStatements() != null ? c.getStatements() : List.of();
      int i = l.indexOf(p.getLeaf());
      return i >= 0 && i + 1 < l.size() ? l.get(i + 1) : null;
    }

    private static boolean nextIsSafe(TreePath p, Symbol what, boolean lock, VisitorState s) {
      StatementTree n = nextStatement(p);
      // boolean refreshed = false; cannot fail.
      while (n instanceof VariableTree v && (v.getInitializer() == null || v.getInitializer() instanceof LiteralTree)) {
        p = new TreePath(p.getParentPath(), n);
        n = nextStatement(p);
      }
      // if (closed) { release(); throw ..; } at the end of a method that takes for its caller.
      if (n instanceof IfTree i && i.getElseStatement() == null && !anyCall(i.getCondition(), true, m -> true) && safe(i.getThenStatement(), what, lock, s)) {
        TreePath after = new TreePath(p.getParentPath(), n);
        return nextStatement(after) == null && after.getParentPath().getParentPath().getLeaf() instanceof MethodTree || nextIsSafe(after, what, lock, s);
      }
      if (n != null) return safe(n, what, lock, s);
      // try { acquire(); } catch (InterruptedException e) { throw ..; } and then the try that releases.
      if (p.getParentPath().getParentPath().getLeaf() instanceof TryTree y && y.getBlock() == p.getParentPath().getLeaf() && y.getFinallyBlock() == null
          && y.getCatches().stream().allMatch(c -> leaves(c.getBlock()))) return nextIsSafe(p.getParentPath().getParentPath(), what, lock, s);
      // The last statement of the then-branch or of a block: what follows the block runs next.
      TreePath up = p.getParentPath();
      return up.getLeaf() instanceof BlockTree && up.getParentPath().getLeaf() instanceof IfTree && nextIsSafe(up.getParentPath(), what, lock, s);
    }

    private static boolean leaves(BlockTree b) {
      List<? extends StatementTree> l = b.getStatements();
      return !l.isEmpty() && (l.get(l.size() - 1) instanceof ThrowTree || l.get(l.size() - 1) instanceof ReturnTree);
    }

    private static boolean safe(StatementTree t, Symbol what, boolean lock, VisitorState s) {
      if (t instanceof BlockTree b) return !b.getStatements().isEmpty() && safe(b.getStatements().get(0), what, lock, s);
      if (!(t instanceof TryTree y)) {
        // Giving it straight back.
        return t instanceof ExpressionStatementTree e && e.getExpression() instanceof MethodInvocationTree c && what.equals(ASTHelpers.getSymbol(ASTHelpers.getReceiver(c)))
            && Set.of("release", "unlock").contains(ASTHelpers.getSymbol(c).name.toString());
      }
      if (y.getFinallyBlock() != null && releases(y.getFinallyBlock(), what, lock, s)) return true;
      for (CatchTree c : y.getCatches()) if (isExactly(ASTHelpers.getType(c.getParameter().getType()), "java.lang.Throwable", s) && releases(c.getBlock(), what, lock, s)) return true;
      return false;
    }
  }

  /** A call or method reference that belongs inside one wrapper type. */
  abstract static class Raw extends BugChecker implements BugChecker.MethodInvocationTreeMatcher, BugChecker.MemberReferenceTreeMatcher, BugChecker.NewClassTreeMatcher {
    abstract String banned(MethodSymbol m, VisitorState s);
    private Description check(MethodSymbol m, Tree t, VisitorState s) {
      String why = m == null ? null : banned(m, s);
      return why == null ? Description.NO_MATCH : report(this, t, why);
    }
    @Override public Description matchMethodInvocation(MethodInvocationTree t, VisitorState s) { return check(ASTHelpers.getSymbol(t), t, s); }
    @Override public Description matchMemberReference(MemberReferenceTree t, VisitorState s) { return check(ASTHelpers.getSymbol(t), t, s); }
    @Override public Description matchNewClass(NewClassTree t, VisitorState s) { return check(ASTHelpers.getSymbol(t), t, s); }
  }

  /** Rule a-repeating-task-catches-its-own-errors. */
  @BugPattern(name = "RawSchedule", severity = SeverityLevel.ERROR, summary = "A repeating task that throws once never runs again")
  public static final class RawSchedule extends Raw {
    @Override String banned(MethodSymbol m, VisitorState s) {
      if (declared(m, "java.util.concurrent.ScheduledExecutorService", Set.of("scheduleAtFixedRate", "scheduleWithFixedDelay"), s)) return "use Repeating.every or Repeating.after";
      if (isA(m.owner.type, "java.util.Timer", s) && (m.isConstructor() || m.name.toString().startsWith("schedule"))) return "one throwing task ends a Timer and every task in it";
      return null;
    }
  }

  /** Rule a-permit-is-given-back-once-on-every-path, the strict half. */
  @BugPattern(name = "RawSemaphore", severity = SeverityLevel.ERROR, summary = "A bare permit can be lost or given back twice")
  public static final class RawSemaphore extends Raw {
    @Override String banned(MethodSymbol m, VisitorState s) {
      return declared(m, "java.util.concurrent.Semaphore", Set.of("acquire", "acquireUninterruptibly", "tryAcquire", "release"), s) ? "use Permit.take, Permit.run or Permit.during" : null;
    }
  }

  /** Rule a-queue-without-a-bound-has-no-overload-behaviour. */
  @BugPattern(name = "UnboundedQueue", severity = SeverityLevel.ERROR,
      summary = "Nothing says what this queue does when the consumer falls behind. Give it a bound, or suppress this with the reason")
  public static final class UnboundedQueue extends Raw {
    private static final Set<String> NEVER_BOUNDED = Set.of("java.util.concurrent.ConcurrentLinkedQueue", "java.util.concurrent.ConcurrentLinkedDeque",
        "java.util.concurrent.LinkedTransferQueue", "java.util.concurrent.PriorityBlockingQueue", "java.util.concurrent.DelayQueue",
        "org.jctools.queues.MpscLinkedQueue", "org.jctools.queues.SpscLinkedQueue", "org.jctools.queues.MpscUnboundedArrayQueue", "org.jctools.queues.SpscUnboundedArrayQueue",
        "org.jctools.queues.MpmcUnboundedXaddArrayQueue", "org.jctools.queues.MpscUnboundedXaddArrayQueue");
    private static final Set<String> BOUNDED_BY_ARGUMENT = Set.of("java.util.concurrent.LinkedBlockingQueue", "java.util.concurrent.LinkedBlockingDeque");
    @Override String banned(MethodSymbol m, VisitorState s) {
      String o = owner(m);
      if (m.isConstructor()) {
        if (NEVER_BOUNDED.contains(o)) return m.owner.name + " has no bound";
        if (BOUNDED_BY_ARGUMENT.contains(o) && (m.params().isEmpty() || !m.params().get(0).type.isPrimitive())) return m.owner.name + " without a capacity holds Integer.MAX_VALUE items";
        return null;
      }
      if (o.equals("java.util.concurrent.Executors") && Set.of("newFixedThreadPool", "newSingleThreadExecutor").contains(m.name.toString())) return "Executors." + m.name + " queues without a bound. Build a ThreadPoolExecutor with an ArrayBlockingQueue and a RejectedExecutionHandler";
      if (o.equals("java.util.concurrent.Executors") && m.name.contentEquals("newCachedThreadPool")) return "Executors.newCachedThreadPool starts threads without a bound";
      return null;
    }
  }

  /** Rule a-structure-keeps-the-regime-it-was-proved-under. */
  @BugPattern(name = "RawSingleSidedQueue", severity = SeverityLevel.ERROR,
      summary = "This queue is right only for one producer or one consumer thread, and nothing here holds that. Use MpscInbox, or a wrapper with a SingleOwner for each single side")
  public static final class RawSingleSidedQueue extends Raw {
    @Override String banned(MethodSymbol m, VisitorState s) {
      String n = m.owner.name.toString();
      return m.isConstructor() && owner(m).startsWith("org.jctools.") && (n.startsWith("Mpsc") || n.startsWith("Spsc") || n.startsWith("Spmc")) ? n : null;
    }
  }

  /** Rule a-map-function-leaves-the-map-alone. Follows calls to methods of the same file. */
  @BugPattern(name = "MapFunctionTouchesMap", severity = SeverityLevel.ERROR,
      summary = "This function runs while the map is being changed, and reaches the same map. Work the value out first, then putIfAbsent, or use OnceMap")
  public static final class MapFunctionTouchesMap extends BugChecker implements BugChecker.MethodInvocationTreeMatcher {
    static final Set<String> COMPUTE = Set.of("computeIfAbsent", "computeIfPresent", "compute", "merge");
    @Override public Description matchMethodInvocation(MethodInvocationTree t, VisitorState s) {
      if (!declared(ASTHelpers.getSymbol(t), "java.util.Map", COMPUTE, s)) return Description.NO_MATCH;
      ExpressionTree receiver = ASTHelpers.getReceiver(t);
      if (receiver == null || !(ASTHelpers.getSymbol(receiver) instanceof Symbol.VarSymbol map)) return Description.NO_MATCH;
      // row.compute inside table.computeIfAbsent(k, row -> ..): a field of another object is another map.
      Map<MethodSymbol, MethodTree> bodies = null;
      for (ExpressionTree a : t.getArguments()) {
        Deque<Tree> todo = new ArrayDeque<>();
        Set<Tree> done = new HashSet<>();
        if (a instanceof LambdaExpressionTree l) todo.add(l.getBody());
        else if (a instanceof MemberReferenceTree r && ASTHelpers.getSymbol(r) != null) {
          if (bodies == null) bodies = methodsOf(s);
          MethodTree m = bodies.get(ASTHelpers.getSymbol(r));
          if (m != null) todo.add(m.getBody());
        }
        boolean direct = a instanceof LambdaExpressionTree;
        while (!todo.isEmpty()) {
          Tree body = todo.poll();
          if (!done.add(body)) continue;
          if (touches(body, map, receiver, direct)) return describeMatch(t);
          direct = false;
          if (map.owner instanceof MethodSymbol) continue; // a local map is not in reach of another method
          if (bodies == null) bodies = methodsOf(s);
          Map<MethodSymbol, MethodTree> known = bodies;
          calls(body, false, (m, x) -> {
            ExpressionTree on = x instanceof MethodInvocationTree ? ASTHelpers.getReceiver(x) : null;
            boolean self = m.isStatic() || on == null || on.toString().equals("this");
            if (self && known.containsKey(m)) todo.add(known.get(m).getBody());
          });
        }
      }
      return Description.NO_MATCH;
    }

    /** A structural change or a compute on the same map. In the function itself, any method of it counts. */
    private static boolean touches(Tree body, Symbol map, ExpressionTree receiver, boolean direct) {
      boolean[] r = new boolean[1];
      calls(body, false, (m, x) -> {
        ExpressionTree on = ASTHelpers.getReceiver(x);
        if (on == null || !map.equals(ASTHelpers.getSymbol(on)) || !samePath(on, receiver)) return;
        r[0] |= CHANGES.contains(m.name.toString());
      });
      return r[0];
    }
    private static final Set<String> CHANGES = Set.of("put", "putAll", "putIfAbsent", "remove", "clear", "replace", "replaceAll", "compute", "computeIfAbsent", "computeIfPresent", "merge");

    /** a.map and b.map are two maps, map and this.map one. */
    private static boolean samePath(ExpressionTree a, ExpressionTree b) {
      return strip(a).equals(strip(b));
    }
    private static String strip(ExpressionTree e) { return ASTHelpers.stripParentheses(e).toString().replaceFirst("^this\\.", ""); }
  }
}
