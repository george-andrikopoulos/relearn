"""What keeps a secret out of the output of a Python program. Standard library only. Copy the parts you use."""
import base64, json, logging, re
from urllib.parse import quote, quote_plus, urlsplit


class Secret:
    """[R:a-secret-is-a-type-that-will-not-print]. `reveal` is the one way to the text, so a search finds every use.
    json.dumps, pickle, a deep copy, `==` and an f-string give nothing, and an argument list refuses it:
    [R:a-secret-is-not-an-argument], [R:a-stored-secret-is-never-read-back]."""
    __slots__ = ("_Secret__text",)

    def __init__(self, text):
        self.__text = text

    def reveal(self):
        return self.__text

    def __repr__(self):
        return "Secret(***)"

    __str__ = __repr__

    def __format__(self, spec):
        return "Secret(***)"

    def __reduce__(self):
        raise TypeError("a Secret is not stored")

    def __eq__(self, other):
        raise TypeError("compare the revealed texts with hmac.compare_digest")

    __hash__ = None


def shown(url):
    """[R:a-url-can-hold-a-password]: scheme, host and port. No user, no path, no query, and nothing at all of a text
    that does not parse."""
    try:
        u = urlsplit(url)
        # an unescaped `/`, `?` or `#` in the password ends the host too early, and the `@` is left behind
        if not u.scheme or not u.hostname or "@" in u.path + u.query + u.fragment:
            return "(an address that is not shown)"
        host = f"[{u.hostname}]" if ":" in u.hostname else u.hostname
        if not re.fullmatch(r"[a-z0-9.\-:\[\]]+", host):
            return "(an address that is not shown)"
        return f"{u.scheme}://{host}" + (f":{u.port}" if u.port else "")
    except ValueError:  # its text quotes the address
        return "(an address that is not shown)"


def spellings(secret):
    """Each form in which a program prints `secret`: as it is, in JSON, in a URL, in Base64 also in the middle of a
    longer text (`user:password`), and each line of one with several lines."""
    out = set()
    for s in {secret, *(line for line in secret.splitlines() if len(line) >= Mask.SHORTEST)}:
        in_json = {json.dumps(s)[1:-1], json.dumps(s, ensure_ascii=False)[1:-1]}
        out |= {s, repr(s)[1:-1], *in_json, *(j.replace("/", "\\/") for j in in_json)}
        out |= {re.sub("[<>&]", lambda m: f"\\u{ord(m[0]):04x}", j) for j in in_json}  # Go's encoder
        in_url = {quote(s, safe=""), quote(s), quote_plus(s)}
        out |= in_url | {re.sub("%..", lambda m: m[0].lower(), u) for u in in_url}
        raw = s.encode()
        for before in range(3):  # Base64 looks different at each of the three places in a group
            whole = base64.b64encode(b"\0" * before + raw).decode().rstrip("=")
            inside = whole[(before * 8 + 5) // 6: (before + len(raw)) * 8 // 6]
            if len(inside) >= Mask.SHORTEST:
                out |= {inside, inside.replace("+", "-").replace("/", "_")}
    return {f for f in out if len(f) >= Mask.SHORTEST}


class Mask(logging.Filter):
    """[R:a-mask-knows-one-spelling]. The net below the type: add a secret as soon as it exists, and put this on each
    handler, where the message is whole: `handler.addFilter(mask)`."""
    SHORTEST = 6
    # The names of fields, in any case, with what stands after them.
    FIELD = re.compile(r"""(?i)\b((?:proxy-)?authorization|cookie|x-[\w-]*(?:key|token)|[\w-]*(?:password|passwd|secret|token|api[_-]?key))
                           (["']?\s*[:=]\s*["']?)((?:bearer|basic|token)\s+)?[^\s"',;&}]+""", re.VERBOSE)

    def __init__(self, *secrets):
        super().__init__()
        self._forms, self._pattern = set(), None
        for s in secrets:
            self.add(s)

    def add(self, secret):
        """Raises for a value that is too short: it would mask parts of every line."""
        if len(secret) < self.SHORTEST:
            raise ValueError(f"a secret of less than {self.SHORTEST} characters is not masked")
        self._forms |= spellings(secret)
        # the longest first, so a secret that begins another leaves no tail
        self._pattern = re.compile("|".join(map(re.escape, sorted(self._forms, key=len, reverse=True))))

    def __call__(self, text):
        if self._pattern:
            text = self._pattern.sub("***", text)
        return self.FIELD.sub(r"\1\2***", text)

    def filter(self, record):
        record.msg, record.args = self(record.getMessage()), ()
        if record.exc_info:
            record.exc_text = self(logging.Formatter().formatException(record.exc_info))
            record.exc_info = None  # a later handler would format it again, unmasked
        return True
