import configparser
import gzip
from pathlib import Path


def text(p: Path) -> None:
    with open("a", encoding="utf-8") as f, open("b", "rb") as b, p.open("wb") as w:
        print(f.read(), b.read(), w)
    print(p.read_text(encoding="utf-8"), p.read_text("utf-8"))
    with gzip.open("a") as z, gzip.open("a", "rt", encoding="utf-8") as y:
        print(z, y)
    configparser.ConfigParser().read("x.ini", encoding="utf-8")
