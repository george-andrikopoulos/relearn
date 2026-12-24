"""Laws for a tool runner. To test your own functions, name your module in AGENT_RULES (default: held), with functions of
these names. A name it does not have is an error here, and never a pass."""
import importlib, json, os, subprocess, sys, time

import pytest
from hypothesis import given, settings, strategies as st

yours = importlib.import_module(os.environ.get("AGENT_RULES", "held"))
import held  # the checks themselves

ids = st.integers(0, 10**6)


@st.composite
def histories(draw, whole=True):
    """Messages in which each call has its result, or, when not `whole`, some that lost one."""
    out, n = [], 0
    for calls in draw(st.lists(st.integers(0, 3), max_size=8)):
        if not calls:
            out += [{"role": "user", "content": "hello"}, {"role": "assistant", "content": "yes"}]
            continue
        made = [f"call-{n + i}" for i in range(calls)]
        n += calls
        out.append({"role": "assistant", "content": [{"type": "tool_use", "id": i, "name": "t", "input": {}} for i in made]})
        kept = made if whole else draw(st.lists(st.sampled_from(made), unique=True))
        if kept:
            out.append({"role": "user", "content": [{"type": "tool_result", "tool_use_id": i, "content": "x"} for i in kept]})
    return out


@given(histories(), st.integers(0, 20))
def test_every_cut_keeps_whole_pairs(messages, keep):
    """R:a-tool-call-keeps-its-result"""
    got = yours.cut(messages, keep)
    assert held.half_pairs(got) == []
    assert messages[len(messages) - len(got):] == got
    assert len(got) >= min(keep, len(messages))


@given(histories(whole=False))
def test_a_history_that_stopped_anywhere_is_made_whole(messages):
    """R:a-tool-call-keeps-its-result"""
    got = yours.finish_open_calls(messages)
    assert held.half_pairs(got) == []
    calls = [p["id"] for m in messages for p in held.parts(m, "tool_use")]
    assert [p["id"] for m in got for p in held.parts(m, "tool_use")] == calls


name = st.text("a_.", min_size=1, max_size=40)


@settings(max_examples=300)
@given(st.lists(st.tuples(name, name), unique=True, max_size=40), st.sampled_from([24, 64]))
def test_two_tools_never_share_a_name(pairs, limit):
    """R:a-tool-name-is-short-and-unique"""
    names = [yours.short(s, t, limit) for s, t in pairs]
    assert len(set(names)) == len(pairs)
    assert all(1 <= len(n) <= limit and n.replace("_", "a").replace("-", "a").isalnum() and n.isascii() for n in names)


@given(st.builds(str.__mul__, st.text(st.sampled_from('\n"\x1bé日ab'), max_size=12), st.integers(0, 400)), st.integers(400, 3000), st.integers(4, 90))
def test_an_answer_fits_on_the_wire(text, limit, lines):
    """R:a-tool-answer-has-a-size-limit"""
    got = yours.clip(text, lines, limit)
    assert held.sent(got) <= limit
    assert got == text or "truncated" in got


NEED = {"required": ["path", "recursive"]}
WHOLE = {"path": '/srv/a "b" \\ c', "recursive": True}


@given(st.integers(0, len(json.dumps(WHOLE)) - 1))
def test_a_text_cut_at_any_place_does_not_run(at):
    """R:a-tool-call-with-broken-arguments-does-not-run"""
    with pytest.raises(yours.Refused):
        yours.whole_arguments(json.dumps(WHOLE)[:at], NEED, "tool_use")


def test_whole_arguments_run_and_a_cut_off_message_does_not():
    """R:a-tool-call-with-broken-arguments-does-not-run"""
    assert yours.whole_arguments(json.dumps(WHOLE), NEED, "tool_use") == WHOLE
    assert yours.whole_arguments("", {}, "tool_use") == {}
    for text, schema, stop in (("", NEED, "tool_use"), ("[]", {}, "tool_use"), (json.dumps(WHOLE), NEED, "max_tokens")):
        with pytest.raises(yours.Refused):
            yours.whole_arguments(text, schema, stop)


def link(at, target):
    if os.name == "nt":
        import _winapi
        _winapi.CreateJunction(str(target), str(at))
    else:
        os.symlink(target, at)


def test_a_path_that_leads_outside_is_refused(tmp_path):
    """R:a-file-tool-checks-the-path-after-its-links"""
    for d in ("work", "work-old", "outside"):
        (tmp_path / d).mkdir()
        (tmp_path / d / "k").write_text(d)
    work = tmp_path / "work"
    link(work / "link", tmp_path / "outside")
    assert yours.inside(work, "k").read_text() == "work"
    assert yours.inside(work, "new/deep").is_relative_to(work.resolve())
    for p in ("../work-old/k", "link/k", "link/new", "../outside/k", str(tmp_path / "outside" / "k"), "link/../../outside/k"):
        with pytest.raises(yours.Outside):
            yours.inside(work, p)
    if os.name != "nt":
        os.symlink(tmp_path / "outside" / "made", work / "dangling")
        with pytest.raises(yours.Outside):
            yours.inside(work, "dangling")


BEAT = "import sys,time\nwhile True:\n open(sys.argv[1],'a').write('x'); time.sleep(0.05)"


def test_a_stop_reaches_the_grandchild(tmp_path):
    """R:a-stopped-command-takes-its-children"""
    beats = tmp_path / "beats"
    start = f"import subprocess,sys,time; subprocess.Popen([sys.executable,'-c',{BEAT!r},{str(beats)!r}]); time.sleep(60)"
    size = lambda: beats.stat().st_size if beats.exists() else 0
    with pytest.raises(KeyboardInterrupt), yours.group([sys.executable, "-c", start]):
        end = time.monotonic() + 20
        while not size() and time.monotonic() < end:
            time.sleep(0.05)
        assert size(), "the grandchild did not start, so nothing was tried"
        raise KeyboardInterrupt
    time.sleep(0.3)
    then = size()
    time.sleep(0.6)
    assert size() == then, "the grandchild still writes"


def test_only_the_protocol_reaches_standard_output():
    """R:a-stdio-server-owns-its-stdout"""
    server = ("import os, subprocess, sys\n"
              f"import {yours.__name__} as held\n"
              "out = held.own_stdout()\n"
              "print('banner'); os.write(1, b'from C')\n"
              "subprocess.run([sys.executable, '-c', 'print(\"child\")'])\n"
              "out.write('{\"jsonrpc\": \"2.0\"}\\n'); out.flush()\n")
    here = os.path.dirname(os.path.abspath(yours.__file__))
    got = subprocess.run([sys.executable, "-c", server], cwd=here, capture_output=True, text=True, check=True)
    assert got.stdout == '{"jsonrpc": "2.0"}\n'
    assert "banner" in got.stderr and "from C" in got.stderr and "child" in got.stderr
