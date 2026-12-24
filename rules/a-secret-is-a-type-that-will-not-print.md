+++
tag = "R:a-secret-is-a-type-that-will-not-print"
title = "Hold a secret in a type whose printed form hides it"
error_class = "Keeping a secret in a plain string field, so the first log line, error or debug print of the object that holds it prints the secret"
home = { kind = "domain", name = "disclosure" }
created = "2026-12-23"
origin = "codified"
source = "Commits restic ba802d42; langchain 6564f7e01; opencode 023d5a4af4 -- read 2026-12-23"
status = { kind = "partial", by = "type:house_types::Secret + pack-property:test_the_object_that_holds_a_secret_can_be_printed + pack-property:TestPrintingTheConfigurationShowsNoSecret", uncovered = "whether each secret is put into the type where it enters", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Three projects had fixed it. The examples ran on Python 3.14 and Go."
+++

Nobody writes a line that logs the password. They log the configuration, and it is a field of that.

```python
@dataclass
class Db:
    host: str
    password: Secret                 # with repr and str that return "Secret(***)"

print(Db("db", Secret("s3cret")))    # Db(host='db', password=Secret(***))
json.dumps(asdict(db))               # TypeError: Object of type Secret is not JSON serializable
```

* **Give the secret its own type**, with one method, such as `reveal`, that returns the text. Then a search
  for that name finds each place that reads it.
* **Close every way to print**: the string form, the debug form, and serialising. `field(repr=False)` closes
  the first two, and `json.dumps(asdict(..))` still printed the password.
* **Check nested printing.** Go's `%+v` prints the fields of a struct, `{Host:db Password:s3cret}`. It calls
  `String` on an exported field only: with a field named `password` the hiding type printed `s3cret` too.
  Export the field, or keep a pointer to the text inside the type.
* **In Go, write `GoString` for `%#v` and `MarshalText` for JSON** beside `String`. JSON printed the secret
  without the last one.
* **In Rust, write `Debug` by hand** or use the `secrecy` crate. A derived one prints everything.
* **Make the type where the value enters**, when the configuration is read.
* **Test it**: print the whole configuration and search the result for a known value.

Failure-mode check: **what does printing the object that holds this secret show?**

The general form is `[R:prefer-by-construction]`.
