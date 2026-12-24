"""Laws for what a program prints. To test your own, name your module in DISCLOSURE (default: disclosure), with `Mask`,
`shown` and `Secret` in it. A name it does not have is an error here, and never a pass."""
import base64, dataclasses, importlib, io, json, logging, os, pickle, subprocess, sys
from urllib.parse import quote, quote_plus

import pytest
from hypothesis import assume, example, given, strategies as st

yours = importlib.import_module(os.environ.get("DISCLOSURE", "disclosure"))

secrets = st.text(st.sampled_from("abXY09 /+\"'\\<&@%:é\n"), min_size=8, max_size=30).filter(lambda s: s == s.strip() and "\n\n" not in s)
WAYS = {
    "as it is": lambda s: s, "in JSON": lambda s: json.dumps({"pw": s}), "in JSON, not escaped to ASCII": lambda s: json.dumps(s, ensure_ascii=False),
    "in a URL": lambda s: quote(s, safe=""), "in a form": quote_plus, "in lower-case hex": lambda s: quote(s, safe="").lower() if s.islower() else quote(s),
    "in Base64": lambda s: base64.b64encode(s.encode()).decode(), "in URL-safe Base64": lambda s: base64.urlsafe_b64encode(s.encode()).decode(),
    "in Basic, user a": lambda s: base64.b64encode(f"a:{s}".encode()).decode(), "in Basic, user ab": lambda s: base64.b64encode(f"ab:{s}".encode()).decode(),
    "in Basic, user abc": lambda s: base64.b64encode(f"abc:{s}".encode()).decode(), "by repr": repr,
}


def core(way, s):
    """What must be gone: the text that holds the secret, without the frame that is the same for every secret, and
    without the characters at both ends that a neighbour shares."""
    return WAYS[way](s).strip("{}\"' =")[9:-3]


@given(secrets, st.sampled_from(sorted(WAYS)))
@example('p@ss/w"rd', "in JSON")
def test_no_spelling_gets_through(secret, way):
    """[R:a-mask-knows-one-spelling]"""
    printed = f"before {WAYS[way](secret)} after"
    got = yours.Mask(secret)(printed)
    left = core(way, secret)
    assume(len(left) >= 6 and left not in "before after")
    assert left not in got
    assert got.startswith("before ") and got.endswith(" after")


@given(secrets, st.text("abc", min_size=1, max_size=5))
def test_a_secret_that_begins_another_leaves_no_tail(first, more):
    """[R:a-mask-knows-one-spelling]"""
    assert yours.Mask(first, first + more)(f"x {first}{more}") == "x ***"


@pytest.mark.parametrize("line", ["Authorization: Bearer abc123xyz", "authorization: Basic abc123xyz", '"API_KEY": "abc123xyz"',
                                  "PGPASSWORD=abc123xyz psql", "https://h/x?access_token=abc123xyz&n=1", "X-Api-Key: abc123xyz"])
def test_a_field_is_known_in_any_case(line):
    """[R:a-mask-knows-one-spelling]"""
    assert "abc123xyz" not in yours.Mask()(line)


def test_the_mask_reads_the_whole_message_and_the_traceback():
    """[R:a-mask-knows-one-spelling]"""
    out, log = io.StringIO(), logging.getLogger("mask-test")
    handler = logging.StreamHandler(out)
    handler.addFilter(yours.Mask("not-a-real-one"))
    log.addHandler(handler)
    log.propagate = False
    try:
        raise ValueError("bad value not-a-real-one")
    except ValueError:
        log.exception("%s%s", "not-a-", "real-one")
    assert "not-a-real-one" not in out.getvalue() and "ValueError" in out.getvalue()


@given(st.text("ABC@%:/?#&=\\ .-", min_size=3, max_size=12).filter(lambda s: any(c.isupper() for c in s)), st.integers(0, 2))
def test_an_address_prints_no_password(secret, form):
    """[R:a-url-can-hold-a-password]"""
    url = (f"https://ci:{secret}@h.example:81/x", f"https://h.example/x?token={secret}", f"https://{secret}@h.example")[form]
    # a host is not case sensitive and is shown in lower case, so the password must not come back there either
    assert yours.shown(url) in ("https://h.example:81", "https://h.example", "(an address that is not shown)")


@dataclasses.dataclass
class Db:
    host: str
    password: object


def test_the_object_that_holds_a_secret_can_be_printed():
    """[R:a-secret-is-a-type-that-will-not-print]"""
    db = Db("db", yours.Secret("not-a-real-one"))
    printed = f"{db} {db!r} {db.password} {db.password!s:>20} " + "%s %r" % (db.password, db) + str(vars(db)) + str([db])
    assert "not-a-real-one" not in printed and "db" in printed
    assert db.password.reveal() == "not-a-real-one"


def test_a_secret_is_not_sent_stored_or_put_on_a_command_line():
    """[R:a-stored-secret-is-never-read-back], [R:a-secret-is-not-an-argument]"""
    s = yours.Secret("not-a-real-one")
    for way in (lambda: json.dumps({"password": s}), lambda: pickle.dumps(s), lambda: "Bearer " + s,
                lambda: subprocess.run([sys.executable, "--version", s]), lambda: s == "not-a-real-one"):
        with pytest.raises(TypeError):
            way()
