import configparser
import gzip
import io
import logging
import os
import subprocess  # HIT ruff:TID251
import tempfile
from pathlib import Path


def text(p: Path, mode: str) -> None:
    with open("a") as f, p.open() as g:  # HIT ruff:PLW1514 typed:text-without-encoding
        print(f, g)
    p.read_text()  # HIT ruff:PLW1514 typed:text-without-encoding
    p.write_text("x")  # HIT ruff:PLW1514 typed:text-without-encoding
    with io.TextIOWrapper(io.BytesIO()) as h:  # HIT ruff:PLW1514 typed:text-without-encoding
        print(h)
    with tempfile.NamedTemporaryFile("w") as t:  # HIT ruff:PLW1514 typed:text-without-encoding
        print(t)
    with gzip.open("a", "rt") as z:  # HIT typed:text-without-encoding
        print(z)
    with os.fdopen(3) as d:  # HIT typed:text-without-encoding
        print(d)
    with open("a", mode) as v:  # HIT typed:text-without-encoding
        print(v)
    with open("a", encoding=None) as n:  # HIT typed:text-without-encoding
        print(n)
    print(list(map(open, ["a"])))  # HIT typed:text-without-encoding
    options = {"mode": "w"}
    with open("a", **options) as o:  # type: ignore  # HIT typed:text-without-encoding
        print(o)
    configparser.ConfigParser().read("x.ini")  # HIT typed:text-without-encoding
    logging.FileHandler("x.log")  # HIT typed:text-without-encoding
    subprocess.run(["a"], text=True, check=True)  # HIT typed:text-without-encoding
    subprocess.check_output(["a"], universal_newlines=True)  # HIT typed:text-without-encoding
