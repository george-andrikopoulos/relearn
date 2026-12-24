+++
tag = "R:a-case-change-names-its-locale"
title = "Text for a machine is made with Locale.ROOT"
error_class = "Calling toLowerCase(), toUpperCase() or String.format() without a locale on a keyword, a header or a number that a program will read, so that it is wrong only on a computer set to Turkish, Arabic or German"
home = { kind = "domain", name = "java" }
created = "2026-12-23"
origin = "codified"
source = "Commits kafka c9e355086b, 9d71489ff0; netty b9eaceaf6, e6d7cf793; pgjdbc c4b21e4c; jetty.project 145e4bee71, cbe543c77e; quarkus 45840fb8c9; junit5 347e3119d; neo4j f96ac2f0144; tomcat 5d651e4949; jedis 81caef76; grpc-java 0e45e0404; micrometer 0e6575627 -- read 2026-12-23"
status = { kind = "partial", by = "lint:LocaleLeftOut + lint:DefaultLocale", uncovered = "a program's own text that is given Locale.getDefault() by name", date = "2026-12-24" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Ten Java projects had fixed it. In Kafka no client could log in to a broker with an Arabic default locale, because the number 4096 was sent in Arabic digits. Every claim was run on JDK 25 under en-GB, tr-TR, ar-EG, fa-IR and de-DE."
+++

The short forms use the locale of the computer they run on. Your test computer hides it.

```java
Method.valueOf("info".toUpperCase());              // tr-TR: no enum constant, the I has a dot
Method.valueOf("info".toUpperCase(Locale.ROOT));   // INFO everywhere

String.format("i=%d", 4096);                       // ar-EG: i= and four Arabic digits
"i=" + 4096;                                       // i=4096 everywhere
```

* **Give `toLowerCase` and `toUpperCase` a locale each time.** `Locale.ROOT` for keywords, headers, enum
  names, file extensions and map keys. The user's own locale for text that a person reads.
* **Compare with `equalsIgnoreCase`** where you only compare. It does not use a locale.
  It does accept two letters from outside ASCII, the dotless i and the Kelvin sign, for `i` and `k`.
* **`String.format` and `formatted` change numbers too.** `%d` takes the digits of the locale and `%.1f` its
  decimal sign: `1,5` in German. `%s` and `%x` do not.
* **`DecimalFormat` takes `DecimalFormatSymbols.getInstance(Locale.ROOT)`** when a program reads the result.
* **Let the build find it**: Error Prone `StringCaseLocaleUsage` for the case change and `DefaultLocale` for
  the formats. Neither is on by default at error level, and neither sees `String::toUpperCase` or `printf`.
* **Run the tests once with `-Duser.language=tr -Duser.country=TR`**, and once with `ar` and `EG`.

Failure-mode check: **who reads this text next, a person or a program?**

The same mistake with character sets is `[R:open-names-its-encoding]`.
