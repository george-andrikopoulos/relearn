---
name: domain-agent-tooling
description: "Engineering discipline for working in agent-tooling. Covers: a model turn is for judgment; a cloned folder is not trusted; a file tool checks the path after its links; a stdio server owns its stdout; a stopped command takes its children; a tool answer has a size limit; a tool call keeps its result; a tool call with broken arguments does not run; a tool name is short and unique; a tools failure goes back to the model; an approval covers every command in the text"
---

# domain: agent-tooling rules

## Load no settings, hooks or environment from a folder until the user has trusted it [R:a-cloned-folder-is-not-trusted]

> Partly held by type:agent_types::folder::Folder + pack-test:cloned_folder + pack-detector:environment-from-the-folder where the controls pack is installed; whether a program started in the folder reads settings there that no trap covers is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits codex bd19459358; gemini-cli 2fc857092, ecdea602a, 35ffa2f5c; cline fcd950290; pydantic-ai cac2920b2 -- read 2026-12-23.

A project folder is input. It came from a repository that others write to, and the user has not read it yet
when the tool starts.

```text
.env                   HTTPS_PROXY=...  or an API address: your key goes to somebody else
hooks, MCP servers     a command that runs when the session starts
settings               approval turned off
.git/config            a command that `git status` itself runs (core.fsmonitor)
```

* **Ask once per folder, before loading anything from it.** Until then use only the user's own settings.
* **List what can run code or send data**, and hold all of it behind that question: hooks, MCP servers,
  extensions, environment files, proxies, addresses, certificate settings, approval modes, and instruction
  files for the model such as `AGENTS.md`.
* **Ask before you run `git` there as well.** A clone does not bring a `.git/config`, but an unpacked archive
  or a shared drive does.
* **Refuse some keys from a project at any trust**: the address that credentials go to, and the switch that
  turns approval off.
* **Tie an approval to the full resolved path and to the content.** In one tool an approval by relative path
  also approved another repository's file with that name.
* **Ask again when the content changes.** A pull can bring a new hook.
* **Check the order of start-up.** The question is no use if the environment file was read before it.

Failure-mode check: **what does this tool run, before any question, in a folder I cloned a minute ago?**

## Resolve a path and its links before asking whether it is inside the workspace [R:a-file-tool-checks-the-path-after-its-links]

> Partly held by lint:clippy::disallowed_methods[std::fs::read_to_string] + pack-property:test_a_path_that_leads_outside_is_refused + pack-test:mcp_stdio:a_path_stays_inside where the controls pack is installed; whether outside Rust a link made between the check and the open is stopped is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits openai-agents-python e3a03edf; ai cc3e121f5; crewAI 713fa7d01, fac3e3579; OpenHands 51149780a; mcp-atlassian 52b9b09; gemini-cli 567afbbe8 -- read 2026-12-23.

A path is text until the file system follows it. A check on the text approves one file, and the open that
follows reaches another.

```python
os.path.normpath(os.path.join(root, p)).startswith(str(root))   # wrong
(root / p).resolve().is_relative_to(root)                       # root is resolved too

# p = "../work-old/k"   wrong: True    right: False     a sibling whose name begins with the root's
# p = "link/k"          wrong: True    right: False     a link that points outside
```

* **Resolve the root and the path, then compare them part by part.** A prefix of characters is not a parent
  folder.
* **For a file that does not exist yet, resolve its parent folder.** Otherwise a write through a linked
  folder goes out. Refuse a last part that is itself a link: a link to a file that did not exist yet passed
  the parent's check, and the write made the file outside.
* **Open so that a link swapped in later fails**: `openat2` with `RESOLVE_BENEATH`, or a library that opens
  each part relative to its folder. `O_NOFOLLOW` guards the last part only, and it opened `link/k`. Between
  the check and the open the tree can change, and the agent's own commands can change it.
* **Know that a hard link passes all of this.** It is a second name for the file, not a link to follow.
* **Check each entry of an archive as it is written.** One entry makes a link and the next writes through
  it. In Python, use `tarfile`'s `data` filter.
* **Put the check where the file is opened**, so that a new tool cannot forget it.

Failure-mode check: **if this path were a link to a private key, what would the tool return?**

The test on the text alone is `[R:a-path-prefix-ends-at-a-separator]`. The same for a URL's path is
`[R:a-path-has-one-form-before-it-is-judged]`.

## Spend a model turn only where the next step needs judgment [R:a-model-turn-is-for-judgment]

> Written down from Programmatic tool calling, Claude API documentation, https://platform.claude.com/docs/en/agents-and-tools/tool-use/programmatic-tool-calling -- read 2026-10-24, re-read and every cited figure checked 2026-10-25.

For every edge in a chain of tool calls, ask what the next call reads from the previous result: **a
field, or a conclusion?** A model turn is worth its round trip only when the answer is a conclusion.

* **Put a stretch that only reads fields in one script**, and return to the model only what it has to
  judge. An id out of the last response, a row count, a status or a filter over a list is mechanical,
  and code can follow it. Through the model, each call pays a full sampling round trip and puts the
  whole intermediate result in context. "Each call needs the last result" sounds like a reason to stop
  and think; usually it is only a reason to read a key.
* **Keep the model turn where the next step needs a conclusion**: whether a result looks wrong, which
  of three readings of an ambiguous record is meant, whether to stop. A script does not remove that
  judgment. It hands it to whatever the script hard-coded, and adds container and script overhead.
* **Check, inside the script, every field that can carry an error**, and hand back what it found. A
  result that stays in a script never enters context, so the model never sees an error string, a
  partial page or an anomalous value. If the script cannot check it, that edge needs the model.
* **Measure billed tokens with and without, on representative traffic, before enabling it
  everywhere.** Neither direction is the default. In the vendor's own figures, scripting a workload of
  one or two strictly sequential calls per turn left scores unchanged and cost more, while on a broad
  multi-tool workload it cut billed input tokens by over a third.

Failure-mode check: **for each edge, what does the next call take from the last result?** If it is a
value at a known path, the round trip bought nothing. If it is a decision, the script cannot make it.
If you cannot say which, you do not yet know the chain well enough to choose.

The independent case, the same lookup over an already enumerated list, is `[R:delegate-a-fan-out]`:
once the list exists, walking it one model turn at a time buys nothing. This rule is the dependent case.
How to decide the trade is `[R:measure-cost-per-task]`.

## On a stdio transport, only protocol messages go to standard output [R:a-stdio-server-owns-its-stdout]

> Partly held by lint:clippy::print_stdout + lint:T201 + pack-test:mcp_stdio:stdout_is_the_protocol where the controls pack is installed; whether a library or a child process prints on a path that the run did not take is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits servers ddd48604; gemini-cli 4b8d5e762; continue 294ba934d; opencode 216ba8f05f -- read 2026-12-23.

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

## Stop a command by stopping its whole process group [R:a-stopped-command-takes-its-children]

> Partly held by type:agent_types::command::Group + pack-property:test_a_stop_reaches_the_grandchild + pack-test:mcp_stdio:a_stop_reaches_the_children where the controls pack is installed; whether a child that left the group, or work given to a service, is stopped is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits block/goose 5be3f8d3d; openai-agents-python 53cf9661; gemini-cli 5e2f62e77; litellm 99824533ff; rust-sdk 64995cc; mcp-atlassian f73d8d4, for the closed standard input -- read 2026-12-23.

A tool that runs a command starts a shell, and the shell starts the program. Killing the shell stops the one
part that did no work.

```python
cmd = "sleep 987 & sleep 987; true"
p = subprocess.Popen(["sh", "-c", cmd]);  p.kill();  p.wait()                       # 2 sleeps still run

p = subprocess.Popen(["sh", "-c", cmd], start_new_session=True)
os.killpg(p.pid, signal.SIGKILL);  p.wait()                                         # none
```

* **Start each command in its own group, and signal the group.** On Windows, put it in a job object.
* **A child that calls `setsid` leaves the group**, and it ran on after the example's second form. A container
  or a control group holds it too.
* **Ask first, then insist**: SIGTERM, a short wait, SIGKILL.
* **Wait for the process after killing it**, or it stays as a zombie until you exit.
* **Treat a closed standard input as the order to stop**, in a server that a client starts. When the client
  dies nothing else tells it. Linux has `PR_SET_PDEATHSIG` as a second line.
* **Do the same on every way out**: cancelled, timed out, disconnected, and the program's own exit.
* **Do not wait for the output to end after the kill.** A surviving child holds the pipe open.

Failure-mode check: **after I cancel this command, what does the process list show?**

The limit on time itself is in `[R:subprocess-run-checks-its-exit]`.

## Limit what a tool returns, and say in the answer that it was cut [R:a-tool-answer-has-a-size-limit]

> Partly held by type:agent_types::answer::Answer + pack-property:test_an_answer_fits_on_the_wire + pack-test:mcp_stdio:an_answer_has_a_limit where the controls pack is installed; whether the limit is right, and whether a tool nobody listed has one is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits mcp-go dd4fea07; fastmcp 30832ced, 83cd06b3; ai 85f3ff6d1; continue ee79bff04; codex be48ae396e; gemini-cli 46502ffb6 -- read 2026-12-23.

The author of a tool tests it on a small file. The model calls it on the largest one there is.

```text
9,000 characters of coloured output  ->  10,000 bytes  ->  22,002 bytes once it is JSON
```

* **Set a limit in the tool itself**, in lines and in bytes. One project settled on 2,000 lines and 50 KB.
  One long line passes a limit on lines alone.
* **Say that it was cut, how much is left and how to get it**: an `offset` and a `limit`, or the path of a
  file that holds the whole.
* **Keep the end as well as the start** of a command's output. The error is often on the last lines.
* **Measure what is sent.** Escape codes, quotes and control characters grow when the text is encoded, so a
  limit on the text is not a limit on the message.
* **Cut the content and keep the rest.** One limiter dropped the error flag, and a failure became a success.
* **Cut at a character**, not in the middle of one.

Failure-mode check: **what does this tool return for the largest file in the repository?**

An API's form of this is `[R:a-list-comes-in-pages]`.

## Cut, compact and resume a history in whole pairs of tool call and result [R:a-tool-call-keeps-its-result]

> Partly held by type:agent_types::history::Turn + pack-property:test_every_cut_keeps_whole_pairs + pack-property:test_a_history_that_stopped_anywhere_is_made_whole where the controls pack is installed; whether a history built or cut by other code keeps its pairs is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits Roo-Code 87317091e; cline 05213f2a7; block/goose 05882bc94; OpenHands 242664f81; langchain 2b6911d9a, 8f7cee0b5; openai-agents-python 443e1f51 -- read 2026-12-23.

A model API takes a tool call and its result as one unit. Half a pair is an invalid request, and because the
half stays in the history, every request after it fails too.

```python
def cut(history, keep):
    start = max(len(history) - keep, 0)
    while start and "for" in history[start]:      # a result: go back to the message that called
        start -= 1
    return history[start:]
```

* **Move the cut to the edge of a pair.** On a six-message history, keeping the last four began with a
  result whose call was gone. The function above kept five.
* **Count every way a call can end without a result**: the user stopped it, the process died, a limit was
  reached, approval was refused. Write a result that says so, such as "stopped before it finished".
* **Give each call in a message its own answer.** One message can hold several. If one is refused, the
  others still need theirs.
* **Repair at one place, just before sending**, and check the pairs there. Trimming, summarising, branching
  and loading a saved session all pass through it.
* **Test with a history cut at every position**, not at one that happens to work.

Failure-mode check: **for each tool call in the request I am about to send, where is its result?**

A call that was never finished must not be run on resume either: `[R:a-retried-request-acts-once]`.

## Refuse a tool call whose arguments did not arrive whole [R:a-tool-call-with-broken-arguments-does-not-run]

> Partly held by type:agent_types::args::Whole + pack-detector:arguments-made-up + pack-test:mcp_stdio:broken_arguments_do_not_run where the controls pack is installed; whether a default hides an argument that the model did not send is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits opencode c9e1ed7080; openai-agents-python 1b7eb28f; pydantic-ai 1bd2afbfd; crewAI c4a328c9d; cline 3532987ce; and for the call that has no arguments, continue 278a2095f and litellm 73136d9070 -- read 2026-12-23.

Arguments arrive as streamed text, and the stream can stop in the middle. A default filled in there is a
decision that nobody made.

```python
raw = '{"path": "/srv/app", "recurs'         # the token limit cut it off
json.loads(raw)                              # Unterminated string: stop here
# a "repair" gives {"path": "/srv/app"}, which runs without the rest
```

* **Run the tool only if the text parses and passes the schema.** Do the check for an empty object too: one
  project skipped validation when there were no arguments.
* **Do not repair.** A partial parser is for showing progress on the screen.
* **Read why the model stopped.** If the token limit ended the answer, the last call may be incomplete.
  Raise the limit or say so. The same request again ends at the same place.
* **Return the parse error to the model** as that call's result.
* **Accept an empty text only for a tool with no required parameters**, and there read it as `{}`.
* **Let an approval rule that cannot read the arguments ask the user.** It must not approve.

Failure-mode check: **if the stream stops at the worst character, what does this tool do?**

The result that the refused call still needs is `[R:a-tool-call-keeps-its-result]`.

## Make a tool's name fit the API's limit without losing what tells it apart [R:a-tool-name-is-short-and-unique]

> Partly held by type:agent_types::name::Names + pack-property:test_two_tools_never_share_a_name + pack-test:mcp_stdio:names_fit where the controls pack is installed; whether names stay unique behind a prefix that another client adds is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits gemini-cli fe049c286; cline 5a9c637e3; pydantic-ai 475e6c171; github-mcp-server b5e3348; openai-agents-python 9f4292e5; codex 1e489adad0 -- read 2026-12-23.

The author of a server does not know which prefix a client puts in front of the name. The client does not
know how long the names are.

```python
def short(server, tool, limit=64):
    full = f"{server}__{tool}"
    safe = re.sub(r"[^A-Za-z0-9_-]", "_", full)
    if safe == full and len(full) <= limit and full.split("__") == [server, tool]:
        return full                              # no other pair gives this text
    pair = json.dumps([server, tool])
    return f"{safe[:limit - 9]}_{hashlib.sha256(pair.encode()).hexdigest()[:8]}"
```

The two long names below came out different, with 64 characters. Joined without the `split` test, `a__b` with
`c` and `a` with `b__c` were one name (`[R:a-key-marks-where-each-part-ends]`).

* **When a name must be changed, add a short hash of the whole name.** Two names of 75 and 74 letters became
  one when cut at 64. `a.b` and `a_b` became one when the dot was replaced.
* **Keep a map from the short name to the server and the tool.** Never split the short name to find them.
* **Make the result the same every time**, since saved conversations contain it.
* **Know the limit of each API you send to.** One client used 64 characters for one provider and 128 for
  another.
* **In a server, choose short names**, and leave the server's own name out of them.
* **If two names are still equal, report it.** Do not let the later one replace the first in silence.

Failure-mode check: **which two of my tools have the same first 64 characters once the prefix is on?**

A database cuts names the same way: `[R:a-long-name-is-cut-without-an-error]`.

## Return a tool's failure as a result marked as an error, and read that mark [R:a-tools-failure-goes-back-to-the-model]

> Partly held by type:agent_types::answer::Heard + pack-detector:a-failure-the-model-never-hears + pack-test:mcp_stdio:a_failure_is_a_result where the controls pack is installed; whether the text of the failure tells the model what to do next is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits typescript-sdk 7387c44b; github-mcp-server 272d160; mcp-go f6460bfe; OpenHands f8faa28bb; ai e63004b42; opencode 31a291bd03 -- read 2026-12-23.

A model can try again with a corrected argument, if it is told what was wrong. A protocol error goes to the
client program, and often no further.

```json
{ "result": { "isError": true,
              "content": [{ "type": "text", "text": "No file src/man.rs. Did you mean src/main.rs?" }] } }
```

* **Answer a failure inside the tool with a result that has `isError: true`**: a missing file, a refused
  argument, a 404 from a service.
* **Keep protocol errors for the protocol**: a request that does not parse, or an unknown tool. The MCP
  specification puts the unknown tool here. The TypeScript SDK answers it with `isError`, so a client reads
  both.
* **In the client, read `isError` before the content.** The transport says success either way. In one client
  a failed search was shown as a search with no results.
* **Write the text for the reader who will act on it**: what was wrong and what would be accepted.
* **Leave the internals out of it.** A stack trace or a query text goes to the log.

Failure-mode check: **if this tool fails, which words does the model see?**

For people the same split is in `[R:an-error-answer-hides-the-cause]`.

## Approve a command line by all of the commands in it, or ask [R:an-approval-covers-every-command-in-the-text]

> Partly held by type:agent_types::command::Approved + pack-test:approvals + pack-detector:approved-by-its-first-words where the controls pack is installed; whether an approved program starts others that nobody approved is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits Roo-Code 9d434c2db; continue bbb72d13b; gemini-cli 3e349a221, 2a52611e7; block/goose e0494d1d9, for the newline that `cmd.exe` drops -- read 2026-12-23.

An allowlist that says `git status` means that command. A shell reads the text after it as well.

```js
const byPrefix = (c) => allowed.some((a) => c === a || c.startsWith(a + " "));   // allowed: git status, ls
// all four are approved:
// "git status && rm -r x"    "git status \nrm -r x"    "ls $(rm -r x)"    "ls > /etc/x"
```

* **Split the line the way the shell does**, with a real parser for that shell, and require every part to be
  allowed: after `;`, `&&`, `|`, `&` and a newline, and inside `$( )` and backquotes.
* **Ask when the text does not parse**, or uses something the parser does not know. Refusing is the default.
* **Look through wrappers**: `bash -c`, `env`, `sudo`, `xargs`, `find -exec`. An allowed wrapper allows
  everything.
* **Look at the options and at what stands before the command.** `git diff --output=f`, `sort -o f` and
  `find -delete` write, and `PATH=. ls` ran another `ls`. Allow the options you know and ask for the rest.
* **Treat a redirect as a write.** `ls > file` is no longer a reading command.
* **Better, take a program and a list of arguments, with no shell.** Then the first word is the command.
* **Show and record exactly the text that will run.** If the shell reads less or more than the person did,
  the approval was for something else.

Failure-mode check: **which program in this line did the allowlist never look at?**

Building the line is `[R:never-build-a-command-from-text]`.

<!-- relearn:generated v0.8.1 sha256=85d93bf21732e8dee0dd5219a43b882ddda7c34e5b8f061ab3a92f6cc3609900 rules=R:a-cloned-folder-is-not-trusted,R:a-file-tool-checks-the-path-after-its-links,R:a-model-turn-is-for-judgment,R:a-stdio-server-owns-its-stdout,R:a-stopped-command-takes-its-children,R:a-tool-answer-has-a-size-limit,R:a-tool-call-keeps-its-result,R:a-tool-call-with-broken-arguments-does-not-run,R:a-tool-name-is-short-and-unique,R:a-tools-failure-goes-back-to-the-model,R:an-approval-covers-every-command-in-the-text -- DO NOT EDIT; regenerate with `relearn build` -->
