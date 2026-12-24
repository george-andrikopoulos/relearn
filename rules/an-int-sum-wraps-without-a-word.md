+++
tag = "R:an-int-sum-wraps-without-a-word"
title = "Widen before you multiply or add, and test a limit by subtraction"
error_class = "Computing a size, a time or a limit in `int` or `long` near its maximum, or casting to `long` after the multiplication, so that the result turns negative and a check passes, a wait is skipped or an order is reversed"
home = { kind = "domain", name = "java" }
created = "2026-12-23"
origin = "codified"
source = "Commits tomcat 05de4e7a6f; lettuce 3acddf50, d87474ff; lucene 8506598d7a; flink ea273d29db; pulsar aed1fec3b9 -- read 2026-12-23"
status = { kind = "partial", by = "lint:SumCompared + lint:NarrowCalculation + lint:MathAbsoluteNegative + lint:BadComparable", uncovered = "a running total, a sum handed to a method, a product kept in one type, and a sum of longs", date = "2026-12-24" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Five projects had fixed it. Two of the fixes are in back-off code, which reaches large numbers only after many failures."
+++

Java integers wrap without an error. The type you assign to does not matter, only that of the operands.

```java
long ms = days * 24 * 60 * 60 * 1000;            // int days = 30 gives -1702967296
long ms = (long) days * 24 * 60 * 60 * 1000;     // 2592000000

if (end + count > limit) grow();                 // false when the sum wrapped: -1794967296
if (count > limit - end) grow();                 // true

long wait = Math.min((long) (1000 * Math.pow(2, 70)) + 500, 60_000);     // negative
```

* **Cast the first operand, not the result.** `(long) (a * b)` widens after the damage.
* **Compare by subtraction** when both sides are known not to be negative.
* **Treat `Integer.MAX_VALUE` as "no limit".** Adding 5 to that setting gave a negative limit, which even an
  empty queue exceeds (lettuce 3acddf50).
* **Cap a delay before you add to it** (`[R:a-wait-is-capped-before-it-grows]`). A cast from `double` stops at
  the maximum, and the next addition wraps.
* **Use `Math.addExact`, `multiplyExact` and `toIntExact`** where a wrap is a bug. They throw. A plain
  `(int) (1L << 32)` is 0.
* **Never compare by `x - y`.** It sorted 2000000000 before -2000000000. Write `Integer.compare`.
* **Use `Math.floorMod` for a slot from a hash.** `Math.abs(Integer.MIN_VALUE)` is negative.
* **Let `Duration` and `TimeUnit` do the units**, and test with the largest setting you accept.

Failure-mode check: **with the largest values that can arrive here, is every step still in range?**

This ran on JDK 25. Go says the same in `[R:an-integer-conversion-wraps-silently]`.
