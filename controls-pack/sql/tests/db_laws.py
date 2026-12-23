"""Laws a data layer can be held to, for any DB-API connection. Copy this file; each law names its relearn rule.

Every law raises LawBroken with the reason, and returns None when it held. A law that could not run raises the
database's own error: that is not a pass.
"""
from __future__ import annotations

import threading
import time
from collections.abc import Callable, Iterable, Sequence
from typing import Any

Connection = Any  # sqlite3.Connection or psycopg.Connection


class LawBroken(AssertionError):
    pass


class InjectedFault(Exception):
    """Raised by a Faulty connection in the place of a statement. The code under test must not catch it."""


def rows(conn: Connection, sql: str) -> list[tuple[Any, ...]]:
    return sorted((tuple(r) for r in conn.execute(sql).fetchall()), key=repr)


# --- queries ---------------------------------------------------------------------------------------------------
def unrelated_row_changes_nothing(conn: Connection, query: str, insert: str) -> None:
    """R:a-join-multiplies-before-it-sums, R:not-in-with-a-null-matches-nothing.
    `insert` adds a row the answer does not depend on: a second note, an order with no customer."""
    before = rows(conn, query)
    conn.execute(insert)
    after = rows(conn, query)
    if before != after:
        raise LawBroken(f"an unrelated row changed the answer from {before} to {after}")


def lonely_parent_appears(conn: Connection, query: str, insert: str, expected: tuple[Any, ...]) -> None:
    """R:an-outer-join-is-undone-by-where. `insert` adds a parent with no children."""
    conn.execute(insert)
    found = rows(conn, query)
    if expected not in found:
        raise LawBroken(f"{expected} is not in {found}")


def answers_with_no_data(conn: Connection, query: str) -> None:
    """R:an-aggregate-over-nothing-is-null. Call it on an empty database; a null answer needs its own decision."""
    found = rows(conn, query)
    if not found or any(v is None for r in found for v in r):
        raise LawBroken(f"with no data the answer is {found}")


def pages_show_each_row_once(page: Callable[[Any], tuple[Sequence[Any], Any]], ids: Iterable[Any],
                             between: Callable[[], None] = lambda: None) -> None:
    """R:rows-have-no-order-unless-asked. `page(cursor)` gives (ids, next cursor or None), from None on.
    Fill the table with rows that tie in the visible order. `between` adds a newer row after each page."""
    wanted, seen, cursor = set(ids), [], None
    for _ in range(2 * len(wanted) + 2):
        got, cursor = page(cursor)
        seen += got
        between()
        if cursor is None:
            break
    else:
        raise LawBroken("the pages do not end")
    twice = {i for i in seen if seen.count(i) > 1}
    if twice or wanted - set(seen):
        raise LawBroken(f"shown twice: {sorted(twice)}; never shown: {sorted(wanted - set(seen))}")


def no_scan(conn: Connection, sql: str, params: Sequence[Any] = ()) -> None:
    """R:an-index-is-used-only-if-the-plan-says-so, on SQLite. On PostgreSQL use no_seq_scan."""
    plan = [r[3] for r in conn.execute(f"EXPLAIN QUERY PLAN {sql}", params)]
    if any(line.startswith("SCAN") for line in plan):
        raise LawBroken(f"the plan scans: {plan}")


def no_seq_scan(conn: Connection, sql: str, params: Sequence[Any] = ()) -> None:
    """The same on PostgreSQL. A small table is scanned on purpose, so scans are priced out first."""
    conn.execute("SET LOCAL enable_seqscan = off")
    plan = [r[0] for r in conn.execute(f"EXPLAIN {sql}", params)]
    if any("Seq Scan" in line for line in plan):
        raise LawBroken(f"no index can serve this: {plan}")


# --- writes ----------------------------------------------------------------------------------------------------
def nothing_matched_is_reported(call: Callable[[], Any]) -> None:
    """R:a-write-checks-how-many-rows-it-changed. `call` writes to an id that does not exist."""
    try:
        answer = call()
    except Exception:  # noqa: BLE001  any refusal is a report
        return
    if answer not in (False, 0):
        raise LawBroken(f"it matched no row and answered {answer!r}")


def upsert_keeps_the_rest(conn: Connection, upsert: Callable[[], Any], rest: str) -> None:
    """R:replace-is-a-delete. `rest` selects the columns and the child rows that `upsert` does not name."""
    before = rows(conn, rest)
    if not before:
        raise ValueError("the fixture has nothing to lose")
    upsert()
    after = rows(conn, rest)
    if before != after:
        raise LawBroken(f"the upsert changed what it did not name: {before} became {after}")


def takes_a_long_list(call: Callable[[list[int]], Any], size: int = 70_000) -> None:
    """R:a-statement-has-a-limit-on-its-parameters. An empty list must have a meaning as well."""
    for ids in ([], list(range(size))):
        try:
            call(ids)
        except Exception as e:
            raise LawBroken(f"a list of {len(ids)} is refused: {type(e).__name__}") from e


def text_with_a_nul_is_decided(store: Callable[[str], Any], refusal: type[Exception]) -> None:
    """R:postgres-text-refuses-the-nul. `store` keeps the text cleaned, or refuses it with your own error."""
    for text in ("a\0b", "\0"):
        try:
            store(text)
        except refusal:
            continue
        except Exception as e:
            raise LawBroken(f"a NUL reached the database: {type(e).__name__}") from e


# --- two at once -----------------------------------------------------------------------------------------------
class Slow:
    """A connection that waits after each statement, so that two of them meet between a read and a write."""

    def __init__(self, conn: Connection, seconds: float = 0.15) -> None:
        self._conn, self._seconds = conn, seconds

    def execute(self, *a: Any) -> Any:
        out = self._conn.execute(*a)
        time.sleep(self._seconds)
        return out

    def __getattr__(self, name: str) -> Any:
        return getattr(self._conn, name)


def together(*calls: Callable[[], Any]) -> list[Any]:
    """Runs all at once; gives each one's answer or the exception it raised."""
    gate, out = threading.Barrier(len(calls)), [None] * len(calls)

    def run(i: int, call: Callable[[], Any]) -> None:
        gate.wait()
        try:
            out[i] = call()
        except Exception as e:  # noqa: BLE001  it is the answer
            out[i] = e

    threads = [threading.Thread(target=run, args=(i, c)) for i, c in enumerate(calls)]
    for t in threads:
        t.start()
    for t in threads:
        t.join()
    return out


def two_at_once_add_up(open_: Callable[[], Connection], take: Callable[[Connection], int],
                       left: Callable[[Connection], int], runs: int = 4) -> None:
    """R:a-read-then-write-is-one-transaction. `take` gives how much it took, 0 when refused. What was taken and
    what is left must add up to the start, and what is left is not below 0."""
    conns = [open_() for _ in range(runs + 1)]
    try:
        start = left(conns[0])
        took = together(*(lambda c=c: take(Slow(c)) for c in conns[1:]))
        end = left(conns[0])
    finally:
        for c in conns:
            c.close()
    errors = [e for e in took if isinstance(e, Exception)]
    if errors:
        raise LawBroken(f"one run failed: {type(errors[0]).__name__}: {errors[0]}")
    if end < 0 or sum(took) + end != start:
        raise LawBroken(f"from {start}, {took} were taken and {end} are left")


def one_winner(call: Callable[[], bool], runs: int = 8) -> None:
    """R:a-one-time-code-is-spent-in-one-step and any claim of one thing."""
    won = [w for w in together(*[call] * runs) if w is True]
    if len(won) != 1:
        raise LawBroken(f"{len(won)} of {runs} won")


def either_order_commits(open_: Callable[[], Connection], work: Callable[[Connection, list[int]], Any],
                         ids: list[int]) -> None:
    """R:rows-are-locked-in-one-order. Two sessions, one with the ids reversed."""
    a, b = open_(), open_()
    try:
        out = together(lambda: work(Slow(a), ids), lambda: work(Slow(b), ids[::-1]))
    finally:
        a.close()
        b.close()
    for e in out:
        if isinstance(e, Exception):
            raise LawBroken(f"one was ended: {type(e).__name__}")


# --- migrations ------------------------------------------------------------------------------------------------
class Faulty:
    """A connection that fails at statement number `at` (from 0) in place of running it."""

    def __init__(self, conn: Connection, at: int) -> None:
        self._conn, self.left, self.fired = conn, at, False

    def execute(self, *a: Any) -> Any:
        if self.left == 0:
            self.left, self.fired = -1, True
            raise InjectedFault(a[0])
        self.left -= 1
        return self._conn.execute(*a)

    def __getattr__(self, name: str) -> Any:
        if name in ("executescript", "cursor"):
            raise TypeError(f"{name} hides its statements from this test: run them one at a time with execute")
        return getattr(self._conn, name)


def every_fault_can_be_repeated(old: Callable[[], Connection], migrate: Callable[[Any], Any],
                                dump: Callable[[Connection], Any]) -> None:
    """R:a-migration-runs-whole-or-not-at-all. `old` gives a new copy of a database of the version before.
    A fault at any statement must leave it as it was, and the next start must finish."""
    done = old()
    migrate(done)
    wanted = dump(done)
    done.close()
    for at in range(10_000):
        conn = old()
        before, faulty = dump(conn), Faulty(conn, at)
        try:
            migrate(faulty)
        except InjectedFault as fault:
            conn.rollback()
            if dump(conn) != before:
                raise LawBroken(f"half was kept after a fault at: {fault}") from fault
            try:
                migrate(conn)
            except Exception as e:
                raise LawBroken(f"the next start fails after a fault at: {fault}") from e
            if dump(conn) != wanted:
                raise LawBroken(f"the next start ends elsewhere after a fault at: {fault}") from fault
        finally:
            conn.close()
        if not faulty.fired:
            if at == 0:
                raise ValueError("the migration ran no statement")
            return


def upgraded_equals_new(old: Connection, new: Connection, migrate: Callable[[Any], Any],
                        dump: Callable[[Connection], Any], keep: Sequence[str]) -> None:
    """R:a-migration-is-tested-on-old-data, R:a-table-rebuild-can-delete-the-children. `old` is a kept database of
    a released version with awkward rows in it. `keep` are queries whose answers must not change."""
    before = [rows(old, q) for q in keep]
    if not all(before):
        raise ValueError("a kept table is empty, so nothing could be lost")
    try:
        migrate(old)
        migrate(new)
    except Exception as e:
        raise LawBroken(f"it does not run on old data: {type(e).__name__}: {e}") from e
    for q, was in zip(keep, before):
        if rows(old, q) != was:
            raise LawBroken(f"{q}: {was} became {rows(old, q)}")
    if dump(old) != dump(new):
        raise LawBroken("an upgraded database differs from a new one")


def sqlite_schema(conn: Connection) -> list[tuple[Any, ...]]:
    version = conn.execute("PRAGMA user_version").fetchone()[0]
    return [(version,), *rows(conn, "SELECT type, name, sql FROM sqlite_schema WHERE name NOT LIKE 'sqlite_%'")]


def search_text_is_no_pattern(search: Callable[[str], Iterable], names: Iterable[str] = ("report_1", "reportX1", "50%", "500", "a!b", "a\\b")) -> None:
    """R:search-text-is-escaped-for-like. `search(text)` gives the names that hold the text; the table holds `names`."""
    names = list(names)
    for text in ["_", "%", "report_1", "50%", "!", "\\", "%%", *names]:
        found, wanted = sorted(search(text)), sorted(n for n in names if text.lower() in n.lower())
        if found != wanted:
            raise LawBroken(f"searching for {text!r} finds {found}, not {wanted}")
