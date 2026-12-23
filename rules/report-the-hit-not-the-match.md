+++
tag = "R:report-the-hit-not-the-match"
title = "Report the hit, never the match"
error_class = "Printing, in any output field, what a search found when its whole problem is that it exists, so the output becomes another copy of it"
home = { kind = "domain", name = "disclosure" }
created = "2026-09-05"
origin = "mined"
status = { kind = "partial", by = "hook:banned-name-in-output + pack-detector:secret-file-is-not-printed", uncovered = "a secret that is neither on a banned-terms digest list nor in a file named on the machine's secret-files list -- a generated value the operator never listed, or one that appears JSON-escaped; output of a tool outside the hook's matcher, such as Read; and, for everything the hook does cover, the first printing, because it runs after the tool and can only stop the leak being repeated", date = "2026-10-26" }
incident = "Design-Architecture-Tool M33-A5, 2026-09-05: auditing a repository for an employer-owned product name, a redaction printed `${p%/*}` -- the parent path of each match -- which for a DIRECTORY match is the name itself; the next command printed the paths outright. Two leaks in two commands, during the audit whose entire subject was removing that name, in a repository whose own gate does this correctly by reporting a path and a length and never the match. The correct implementation was open in the same session and did not transfer, because it was read as a property of that artefact rather than of the act."
published_incident = "While auditing a repository to remove a protected name, a redaction printed the parent path of each match instead of the match itself — which for a directory whose own name is the protected one discloses exactly what was being hidden. The next command printed the paths outright. Two disclosures in two commands, during the audit whose entire subject was removing that name, in a repository whose committed detector does this correctly by reporting a location and a length and never the text. The correct implementation was open in the same session and did not transfer, because it had been read as a property of that one artefact rather than of the act of searching for a secret."

[[recurrence]]
date = "2026-10-26"
incident = "Ferridis Windows service survey. Before redeploying a service that serves MCP over loopback HTTP behind a bearer token, the install directory was read to learn how the service was configured, with the stated intent of printing nothing secret -- and the token file was carefully left unprinted. The service wrapper's XML config was then printed whole, and it carried the same token inline as an environment entry. The token reached the transcript and had to be rotated. The redaction covered the file KNOWN to hold the secret and skipped the check the rule names -- for every field about to be printed, can the hidden thing be inside it? -- for a file not known to hold it. Configuration files are where services keep their secrets, so a whole-file print of one is the case the check exists for. The rule was marked graduated to a hook that hashes tool output against a banned-terms list; a generated token is on no list, so the hook could not have fired and the graduation claimed a class its control covers only part of. Status moved to partial with the uncovered part named. The repair afterwards is the rule's own: field names only, and token occurrences reported as counts against the file rather than printed."

[[recurrence]]
date = "2026-12-01"
incident = "A web app's review server. Diagnosing why a reviewer could not sign in, the tail of the development server's log was printed through `sed -E 's/#login=[0-9a-f]+/#login=<redacted>/'`. The log holds single-use sign-in links. The operator had restarted the server from Windows PowerShell 5.1 with `*>> server.log`, which appended UTF-16 text to a UTF-8 file, so the new lines carried a NUL between every character and the pattern matched none of them. The reviewer's live sign-in link and email address reached the transcript whole, under a command whose stated purpose was redacting them. The rule already said never to print a field that can contain the secret. A log line can, and a substitution was trusted to make it safe. The repair is the rule's own: count the matching lines and report the length of the last one, printing nothing from the text."
+++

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
