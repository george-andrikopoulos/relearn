import controls.jctools.MpscInbox;
import org.jctools.queues.MpmcArrayQueue;
final class Feed {
  MpscInbox<String> a() { return new MpscInbox<>(8); }
  MpmcArrayQueue<String> b() { return new MpmcArrayQueue<>(8); }
}
