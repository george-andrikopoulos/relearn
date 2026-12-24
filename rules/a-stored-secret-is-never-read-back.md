+++
tag = "R:a-stored-secret-is-never-read-back"
title = "A settings API accepts a secret and never returns it"
error_class = "Returning a stored setting with its secret in it, to a form, a list or an event stream, so each reader of the settings also gets the credential"
home = { kind = "domain", name = "disclosure" }
created = "2026-12-23"
origin = "codified"
source = "Commits vault 81a5e59e4; minio f3248a4b; nomad dc482bf90; gitea 7a484c078, fa86a4856; litellm ef9fcb1dfe -- read 2026-12-23"
status = { kind = "partial", by = "type:house_types::Credential + pack-property:TestAnAnswerCannotCarryASecret", uncovered = "whether an answer is built from the revealed text, and whether a changed host asks again", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Five projects had fixed it. A sixth, metabase d8dd593518, was read for its front end only. No example was run."
+++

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
