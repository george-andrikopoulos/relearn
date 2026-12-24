---
name: domain-disclosure
description: "Engineering discipline for working in disclosure. Covers: report the hit not the match; a mask knows one spelling; a secret is a type that will not print; a secret is not an argument; a stored secret is never read back; a url can hold a password; employer identity not in public artefacts; names travel with the quote; no tool attribution in public artefacts; repository private by default"
---

# domain: disclosure rules

## Mask a secret in each form it can be printed in, the longest first [R:a-mask-knows-one-spelling]

> Partly held by pack-property:test_no_spelling_gets_through + pack-property:test_a_secret_that_begins_another_leaves_no_tail where the controls pack is installed; whether every output goes through the mask, and in a spelling that it lists is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits airflow c6a4acf8cd, 8400915021; celery c05238bb; cargo f45e34cf5; toolkit 944e6b7 -- read 2026-12-23.

A masker compares text. Between the secret and the log there is usually something that rewrites it.

```python
s = 'p@ss/w"rd'
mask(f"login {s}")                       # login ***
mask(json.dumps({"pw": s}))              # {"pw": "p@ss/w\"rd"}
mask(quote(s, safe=""))                  # p%40ss%2Fw%22rd
re.sub("abc|abcdef", "***", "abcdef")    # ***def, when both are secrets
```

* **Keep the secret out of the output first.** The mask is for what you missed.
* **Register each form that the program can print**: as it is, JSON-escaped, URL-encoded, Base64, and each
  line of one with several lines.
* **Register `user:password` in Base64 as a whole.** The Base64 of the password alone was inside it for the
  user `ab`, and not for `a` or `abc`.
* **Sort by length, longest first**, so a secret that begins another leaves no tail.
* **Compare field names without regard to case**, and by the names each service uses. `Authorization`,
  `authorization` and a `sig=` in a URL are three spellings.
* **Mask a value made at run time as soon as it exists**: an exchanged token, a signed URL.
* **Do not register an empty or a very short value.** It would mask parts of every line.
* **Mask the whole message, not each piece.** A secret that arrives in two pieces matches neither.

Failure-mode check: **after JSON, a URL and a line break, is it still the text that I search for?**

## Hold a secret in a type whose printed form hides it [R:a-secret-is-a-type-that-will-not-print]

> Partly held by type:house_types::Secret + pack-property:test_the_object_that_holds_a_secret_can_be_printed + pack-property:TestPrintingTheConfigurationShowsNoSecret where the controls pack is installed; whether each secret is put into the type where it enters is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits restic ba802d42; langchain 6564f7e01; opencode 023d5a4af4 -- read 2026-12-23.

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

## Pass a secret by file, standard input or environment, never as an argument [R:a-secret-is-not-an-argument]

> Partly held by type:house_types::Secret + pack-property:test_a_secret_is_not_sent_stored_or_put_on_a_command_line where the controls pack is installed; whether a revealed secret, or one in a script, goes on a command line is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits grafana 5219aa459d; acme.sh dac7a3d2; gitea c7f231400; airflow af5e469f8c; argo-cd c012702ce -- read 2026-12-23.

The arguments of a running program are public on most machines. Its environment can be read only by the same
user and by root.

```bash
some-tool --password s3cret &
ps -eo args | grep -c '[-]-password s3cret'      # 1

curl --config - https://api.example.com <<EOF    # curl reads its options from standard input
header = "Authorization: Bearer $TOKEN"
EOF
```

* **In a tool you write, take the secret from a file or from standard input**: `--password-file`, with `-`
  for standard input.
* **If the flag must stay, warn when it is used**, and name the other way in the help.
* **In a script, use the tool's file or input option**, or its variable: `PGPASSFILE`, `curl --config -`.
* **A shell's built-in `printf` starts no process**, so `printf %s "$TOKEN" | tool` shows nothing. A
  separate program such as `sed` with the secret in its arguments does.
* **Create the file closed to others**, with `umask 077` before it is written. A file that is already there
  keeps its mode, so remove it first.
* **Escape `"` and `\` in a value for `curl --config`.** The token `a"b` arrived as `a`.
* **Prefer a file to the environment for a long-running service.** Children inherit the environment, and
  crash reports print it.

Failure-mode check: **while this runs, what does `ps -eo args` show to another user?**

## A settings API accepts a secret and never returns it [R:a-stored-secret-is-never-read-back]

> Partly held by type:house_types::Credential + pack-property:TestAnAnswerCannotCarryASecret where the controls pack is installed; whether an answer is built from the revealed text, and whether a changed host asks again is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits vault 81a5e59e4; minio f3248a4b; nomad dc482bf90; gitea 7a484c078, fa86a4856; litellm ef9fcb1dfe -- read 2026-12-23.

The page needs to know that a password is set. It does not need the password.

```json
{ "host": "mail.example", "user": "app", "password_set": true }
```

* **Return whether it is set, and perhaps when it changed.** Not a part of it, and not a row of stars as
  long as it is.
* **On a write, no value means keep the old one.** Clearing it is a separate action that somebody asks for.
* **Never save the placeholder.** A form that shows `****` sends `****` back, and the stored secret is gone.
* **Ask for the secret again when its address changes.** Otherwise whoever may edit the host can have the
  stored password sent to a host of their own.
* **List what may be returned.** Vault had a list of names to delete, and a new kind of credential was not
  on it.
* **Cover the other ways out**: the event stream, the audit log, the export, and secrets inside a map of
  headers.
* **A backup that must restore the system is the exception.** It holds the secret, so give it a permission of
  its own and encrypt it. Minio leaves its export whole on purpose.

Failure-mode check: **which response, event or export would contain this value if I searched them all for
it?**

The general form is `[R:an-answer-is-not-the-database-row]`.

## Remove the password from a URL before it is logged or put in an error [R:a-url-can-hold-a-password]

> Partly held by type:house_types::Address + lint:clippy::disallowed_types[url::Url] + pack-property:FuzzShown where the controls pack is installed; whether an address kept as text, or a library's error, is printed is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits uv f0f6418cc; celery 30649dbd; dbmate 11c251b, 7f13893; gitleaks 7a6183d; mattermost dacac2e3e; gitea 03fce8f3d; pip 9eccfae10; litellm 1ac9cb2a1d -- read 2026-12-23.

A URL looks like an address, and people log addresses. This kind carries its own key.

```go
u, _ := url.Parse("https://ci:s3cret@git.example/x?token=abc")
fmt.Println(u)                                        // https://ci:s3cret@git.example/x?token=abc
fmt.Println(u.Redacted())                             // https://ci:xxxxx@git.example/x?token=abc
_, err := url.Parse("postgres://app:s3cret%zz@db/shop")
fmt.Println(err)                                      // parse "postgres://app:s3cret%zz@db/shop": ...
```

* **Parse the URL and rebuild it without the secret.** A pattern is fooled: `://[^:]+:[^@]+@` on the
  password `p@ss` left `ss` in the log.
* **Deal with the query as well.** `Redacted` left `token=abc`. A signed URL has its signature there.
* **Drop the user name too.** A token often stands in its place: `Redacted` printed `https://TOKEN@git.example`
  whole.
* **When it does not parse, print none of it.** The parse error quotes the text, and an odd character in a
  password is one reason for that error.
* **Do not pass on a driver's or an HTTP client's error unread.** Go's client hides the password in its
  error and keeps the query.
* **Log the parts you need**: host, port, database name.

Failure-mode check: **if the password contained `@` or `%`, what would this line print?**

Masking known values everywhere is `[R:a-mask-knows-one-spelling]`.

## An employer name, internal product name or role title never reaches a public artefact [R:employer-identity-not-in-public-artefacts]

> Partly enforced by gate:scripts/no-banned-names.sh; role titles and names not on the list, and any repository without the gate is held by this instruction alone.

An employer's name, an internal product name and a role title never reach an artefact with a
public audience. That audience includes a repository and its history, a paper, a talk and an
issue.

* **Check what the history contains, not only the file.** The artefact is wider than the file. A
  repository publishes its history, not its working tree. Branch names, commit messages, commit
  *trees*, tags, issue text and release notes all travel. A name removed from `main` today is
  still in the clone somebody took last month. Fix the working tree if you like; the honest
  question is what the history contains.
* **Keep the protected list out of the repository, and have the gate read it from outside.** The
  list is machine-local, and that is not an oversight. A committed list of terms to avoid is a
  published list of the things being protected. A short name normalises to a handful of
  characters, so publishing the salt publishes the name.
* **Make a gate with no list fail, not pass.** A disarmed detector reporting clean is worse than
  no detector, because it ends the inquiry `[R:guarantee-needs-a-reader]`.
* **Report a location and a length, never the match.** The output of a search for a protected
  name is another copy of it. The copy can be in the matched text, a context line, a path whose
  last component *is* the name, or an error message. `[R:report-the-hit-not-the-match]` is the
  authority; this rule is the reason it matters here.
* **Home this policy in the layer that loads for every session in every repository.** A
  conditionally-loaded home does not hold it. A disclosure rule that is in force only when some
  unrelated workflow happens to load is in force on the days you did not need it. The specialised
  home keeps a pointer `[R:one-home-per-rule]`.
* **Treat every quotation as a leak path.** Quoting is the leak nobody plans. An incident
  description, a paper, a talk and a bug report each copy text *out* of the repository that was
  protecting it. The text lands in one whose detector has never heard of the term
  `[R:names-travel-with-the-quote]`.

Failure-mode check, before any artefact becomes public: **does the history contain it, and which
repository's detector covers the destination?** If the answer to the second is the repository the
text came from, nothing covers where it is going.

## Quoting an incident carries its names past the gate that was holding them [R:names-travel-with-the-quote]

> Partly enforced by test:every_authored_field_that_travels_is_offered_to_the_scan; identifiers not on the list is held by this instruction alone.

A detector for private identifiers is scoped to a tree. It is a list of names somebody
enumerated, matched against the files of one repository, and it is correct exactly there. Every
quotation moves content across that boundary, and none of it moves the check. The identifier may
be a product name, a customer, a hostname or a path.

```text
Source:       a private repository with a working detector for the name, green throughout
Quotation:    the name, copied verbatim into a rule's incident field in a public repository
Destination:  no gate for the name, which is in the public repository's history
```

* **Before an incident, a log line, a trace or a path leaves the repository that holds it, scan
  the destination with the source's own detector.** The destination's detector does not know the
  name. The paper, the public rule corpus, the issue comment and the conference slide each inherit
  the source's *names* and none of its *gates*. The source stays green, because nothing about it
  changed.
* **Expect the leak where the discipline is working.** A rule with no provenance cannot be
  audited, so the incident narrative is mandatory. A narrative is verbatim by nature, because the
  specifics make it interpretable. The very field that makes a correction durable is the one that
  carries the name out.
* **Put the check at the boundary the content crosses**: the publication, not the repository.
* **Where the destination is public, keep the matcher in the artefact and the list outside
  it.** The term list usually cannot be committed alongside: a salted digest of a short name is a
  few million candidates, and publishing the list discloses what it detects.
* **Make the absence of the list an ERROR, not a pass.** Otherwise the gate arrives disarmed and
  reports the same green as a clean tree `[R:guarantee-needs-a-reader]`.

Failure-mode check, before anything private is quoted anywhere: **which repository's detector
covers the file I am about to write into?** If the answer is the repository the quotation came
FROM, nothing covers the destination.

* `[R:report-the-hit-not-the-match]` is the sibling: it governs the moment a search prints what
  it found. That one is about output. This one is about content coming to rest in a second
  artefact, where it is committed, pushed, indexed and mirrored. The identifier is the same and
  the surface differs. The fixes do not substitute for one another.

## Tool attribution is off by decision and verified, never off by assumption [R:no-tool-attribution-in-public-artefacts]

> Partly enforced by hook:no-tool-attribution + gate:scripts/commit-message-check.sh, and by pack-test:no-tool-trailer where the controls pack is installed; a commit in a clone where the commit-msg hook is not set up, the tool's own attribution setting, document metadata, and history already pushed is held by this instruction alone.

Attribution a tool inserts on your behalf is **off by decision and verified**, never off by
assumption. The default is on, and the artefact is published. Commit trailers, generated-file
headers, document properties and export metadata come from tooling that defaults to identifying
itself.

```
git log --format='%(trailers:key=Co-Authored-By)' | grep -c 'Co-Authored-By:'   # the field
git log --grep='Co-Authored-By' --oneline | wc -l                              # the text: over-counts
```

* **Turn the setting off, and read the setting.** Where a disclosure policy forbids attribution,
  nobody's intention to comply satisfies it. The setting being off satisfies it, together with
  someone having read the setting rather than a sentence about it.
* **Name the key, and read the key.** A note saying it is disabled is not the disabling. This
  failure mode is specific, and it is worse than simple omission. A line in an always-loaded
  document asserting *"attribution is disabled globally in the config"* ends the inquiry for every
  reader who meets it. That includes the reader who would otherwise have checked.
  `[R:guarantee-needs-a-reader]` is the general form.
* **Check the artefact, not the intention**: the real history, the generated header in a real
  output file, the document properties of a real export. A policy of this kind is falsifiable in
  one command. Until that command has run, the compliance position is unknown rather than good.
* **Count the field, not the text.** Otherwise the count is wrong the moment you write about it.
  A search for the literal string matches prose that *mentions* it: this rule, the commit that
  fixed it, the incident note. The instrument inflates exactly as the subject gets discussed
  `[R:detector-excludes-own-definitions]`. Ask git for the parsed trailer, as above, instead of
  grepping the message. Measured on the day this rule was written, the two disagreed by two. The
  gap was widening with every commit describing the problem.
* **Read an audit as a measurement of a day, not a description of a configuration.** "Zero found
  on the 16th" is a fact about the 16th. It becomes a false claim the moment it is carried forward
  as though it described a setting `[R:check-the-claim-you-inherit]`.
* **Fix the default before the next push.** Publication is the boundary that matters. A trailer
  in an unpushed commit is an edit. The same trailer pushed is a disclosure that deletion does not
  undo, because clones, forks and mirrors do not take the deletion with them.
* **Treat the already-published set as a separate decision, with its own cost.**

Failure-mode check, for any tool that can sign its own work: **what would I see if this were on,
and have I looked at that rather than at a document about it?**

## Report the hit, never the match [R:report-the-hit-not-the-match]

> Partly enforced by hook:banned-name-in-output, and by pack-detector:secret-file-is-not-printed where the controls pack is installed; a secret that is neither on a banned-terms digest list nor in a file named on the machine's secret-files list -- a generated value the operator never listed, or one that appears JSON-escaped; output of a tool outside the hook's matcher, such as Read; and, for everything the hook does cover, the first printing, because it runs after the tool and can only stop the leak being repeated is held by this instruction alone.

> Has recurred 2 time(s) since it was written; most recently 2026-12-01.

When you search for a thing whose whole problem is that it exists, your search output is another
copy of it. The thing may be a secret, a credential, a banned name or someone's personal data.

```text
Leaks:  print the parent path of each match instead of the match. Where a directory's own
        name is the protected one, that path discloses it.
Leaks:  sed 's/secret/<redacted>/' over the text. When the pattern misses, the secret
        prints, looking redacted.
Safe:   report a location, a count and a length. Print nothing from the text.
```

* **Report location, count and length.** Never print the matched text, or any field that can
  contain it.
* **Check every field before the output leaves your hands.** The fields include the path, the
  parent directory, the filename, a context line, an error message and a commit summary. If you
  cannot answer for one of them, drop that field. A path whose last component IS the name defeats
  a redaction that prints the parent. `find | xargs` prints the path whole.
* **Hold ad-hoc work to this exactly as you hold a committed detector.** The ad-hoc half is the
  half that fails. A one-off shell pipeline, a `grep -o`, a loop written to answer one question
  and the sentence you type afterwards are all publication surfaces. So is the transcript. A
  carefully built scanner in the same repository does not cover you; it covers its own output.
* **Compute counts and lengths from the text, and print nothing from it.** A redaction by
  substitution does not drop the field. `sed 's/secret/<redacted>/'` over text that can hold the
  secret fails open the moment its pattern misses. Another encoding, an escape or a line wrap is
  enough. The secret then reaches the transcript looking redacted.

Failure-mode check: **for every field I am about to print, can the thing I am hiding be inside
it?**

* `[R:detector-excludes-own-definitions]` is a sibling, deliberately not merged. It is the
  false-positive half of self-reference: a check that matches its own text is always red, gets
  muted, and leaves the system looking guarded. This rule is the disclosure half. The shape is the
  same, the failure is opposite, and the fixes differ: strip comments there; never emit the match
  here.
* `[R:names-travel-with-the-quote]` is the third face of the same identifier: not printing it,
  but writing it down somewhere with a wider audience.

## A repository is created private; going public is an explicit decision [R:repository-private-by-default]

> Partly enforced by hook:no-public-repo-create, and by pack-detector:ask-before[public-repository] + pack-detector:ask-before[made-public] where the controls pack is installed; a create typed at a shell prompt, through the web UI or through the REST API -- the hook reads written files, not commands is held by this instruction alone.

A new repository is created **private**. Going public is a decision somebody takes, states and
can point at. The asymmetry is the whole argument: one default has an undo, and the other has not.

```text
Default:    gh repo create my-tool --private --source . --push
Exception:  gh repo create my-tool --public --source . # allow:public-repo: the sanctioned public mirror
```

* **Pass the visibility flag explicitly at creation, rather than auditing visibility
  afterwards.** Default-public is publication by omission. By the time anyone notices, the
  decision is taken, by whoever typed the create command fastest.
* **Treat the two defaults as unequal.** They are not symmetric choices with different odds.
  Making a private repository public is reversible only in the sense that matters least: the
  button flips back, and the clones, forks, mirrors and archived crawls do not. Making a public
  repository private does not unpublish it.
* **Name each exception, and say why.** Where a repository is genuinely meant to be public, say
  which one it is. "This one is public" is then a fact a reader can check. Without the name, it is
  a state somebody assumes was intended.
* **Before any visibility change, check the history, not the tip.** The history is the artefact.
  A repository that goes public publishes every commit tree, message, branch name and tag.
  `[R:employer-identity-not-in-public-artefacts]` says what to check for. A detector that has no
  list must fail, not pass.

Failure-mode check, at creation: **did I choose this visibility, or accept it?**

<!-- relearn:generated v0.9.0 sha256=7f8bd35764fc422a26aba80288ad33ed7bd432bf7f9b69cfe425ded40742b606 rules=R:a-mask-knows-one-spelling,R:a-secret-is-a-type-that-will-not-print,R:a-secret-is-not-an-argument,R:a-stored-secret-is-never-read-back,R:a-url-can-hold-a-password,R:employer-identity-not-in-public-artefacts,R:names-travel-with-the-quote,R:no-tool-attribution-in-public-artefacts,R:report-the-hit-not-the-match,R:repository-private-by-default -- DO NOT EDIT; regenerate with `relearn build` -->
