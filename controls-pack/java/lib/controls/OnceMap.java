package controls;

import java.util.Map;
import java.util.Objects;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.CompletionException;
import java.util.concurrent.ConcurrentHashMap;
import java.util.function.Function;

/**
 * A memo that loads each key once, outside the map. A loader may use the map, for other keys. Asking for a key inside its
 * own load fails at once, where computeIfAbsent throws for some keys and waits for ever for others.
 */
public final class OnceMap<K, V> {
  private final Map<K, Load<V>> map = new ConcurrentHashMap<>();

  private static final class Load<V> {
    final Thread by = Thread.currentThread();
    final CompletableFuture<V> value = new CompletableFuture<>();
  }

  /** The value of key. A failed load is thrown to everybody who waited, and is not kept. */
  @SuppressWarnings("CatchesEverything") // handed to the waiters and thrown on
  public V get(K key, Function<? super K, ? extends V> loader) {
    Load<V> mine = new Load<>();
    Load<V> other = map.putIfAbsent(key, mine);
    if (other != null) {
      if (other.by == Thread.currentThread() && !other.value.isDone()) throw new IllegalStateException("the load of this key asks for the key itself");
      return other.value.join();
    }
    try {
      V v = Objects.requireNonNull(loader.apply(key), "the loader gave null");
      mine.value.complete(v);
      return v;
    } catch (Throwable t) {
      map.remove(key, mine);
      mine.value.completeExceptionally(t instanceof CompletionException c && c.getCause() != null ? c.getCause() : t);
      throw t;
    }
  }

  public void forget(K key) {
    map.remove(key);
  }
}
