+++
tag = "R:a-sign-in-starts-a-new-session"
title = "A sign-in starts a new session, with a new identifier"
error_class = "Keeping the session identifier from before the sign-in, so that someone who planted or saw it is signed in as the user"
home = { kind = "domain", name = "iam" }
created = "2026-12-23"
origin = "codified"
source = "Commits passport 7e9b9cf, a77271f; gitea bcc13f388; grafana 1e5778174c; authelia 3816aa4df, bf517e6bd -- read 2026-12-23"
status = { kind = "partial", by = "type:E0382 + pack-test:blackbox:a-sign-in-starts-a-new-session", uncovered = "a new password or a higher right in the middle of a session", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Four projects had fixed it. The planted cookie was run against express-session on Node 24, with and without the call."
+++

The identifier in the cookie is the key to the session. If it was there before the sign-in, someone else
may know it: from a shared computer, a sister site that can set cookies, or a link.

```js
app.post("/login", async (req, res, next) => {
  const user = await verify(req.body);
  if (!user) return res.sendStatus(401);
  req.session.regenerate((err) => {            // a new identifier; the old one is dead
    if (err) return next(err);
    req.session.userId = user.id;
    res.redirect(303, "/");
  });
});
```

Without `regenerate`, the cookie planted before the sign-in answered as the user. With it, as nobody.

* **Make a new identifier at every rise in rights**: the password, the second factor, the switch to an
  administrator. Authelia did it for the first factor and later for the second.
* **Delete the old session in the store.** A new cookie alone leaves the old key working.
* **Carry over by name what must survive**, such as a basket. Copying the whole object copies what an
  attacker put there.
* **Accept only identifiers that you made.** An unknown one gets a new session, not one under that name.
* **End the session at sign-out in the store too**, not only in the browser.
* **Name the cookie with `__Host-`**, and set `Secure`, `Path=/`, `HttpOnly` and `SameSite`. No sister site can
  then set it. With a `Domain`, or another path, the browser refuses the cookie.
* **Test it**: take a cookie, sign in with it, and use the old value again. It must be nobody.

Failure-mode check: **if I knew this browser's cookie an hour before the sign-in, what can I do now?**

What else ends a session is `[R:a-credential-expires-and-has-an-owner]`.
