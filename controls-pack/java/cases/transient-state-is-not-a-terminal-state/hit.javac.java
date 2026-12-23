import controls.PollState; import controls.jctools.MpscInbox;
final class Reader {
  int step(MpscInbox<String> in) { return switch (in.poll(s -> { })) { case ITEM -> 1; case EMPTY -> 0; }; } // expect: compiler.err.not.exhaustive
}
