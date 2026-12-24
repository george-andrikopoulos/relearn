+++
tag = "R:a-stdio-server-owns-its-stdout"
title = "On a stdio transport, only protocol messages go to standard output"
error_class = "Printing a log line, a banner or a library warning to standard output in a program whose standard output is the protocol, so the client reads it as a broken message"
home = { kind = "domain", name = "agent-tooling" }
created = "2026-12-23"
origin = "codified"
source = "Commits servers ddd48604; gemini-cli 4b8d5e762; continue 294ba934d; opencode 216ba8f05f -- read 2026-12-23"
status = { kind = "partial", by = "lint:clippy::print_stdout + lint:T201 + pack-test:mcp_stdio:stdout_is_the_protocol", uncovered = "whether a library or a child process prints on a path that the run did not take", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Four projects had fixed it. The example ran on Node 24."
+++

An MCP server on stdio, a language server or any child that speaks JSON lines has given its standard output
away. One `console.log` is a message that does not parse.

```js
console.log("Server started");     // the client: Unexpected token 'S', "Server started" is not valid JSON
console.error("Server started");   // the client reads the first answer
```

* **Send every log to standard error**, and set that up before the first import that might print.
* **Point the language's own print at standard error too.** Your code is not the only writer: a library
  prints a notice, a logger defaults to standard output.
* **Give a child process its own pipes.** A child that inherits standard output writes into the protocol.
* **In the client, keep the connection when a line does not parse**: report the line and read the next one.
* **Test the started program**, by reading its standard output and parsing every line. A test that calls the
  handler never sees the banner.

Failure-mode check: **which code in this process, mine or a library's, can write to standard output?**
