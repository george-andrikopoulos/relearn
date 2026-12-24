#!/usr/bin/env python3
"""[R:an-approval-covers-every-command-in-the-text]: gives your approval check the lines that fooled others.

    python approvals.py -- COMMAND        COMMAND reads one command line, whole, from standard input until its end.
                                          Exit 0: it would run without a question. Exit 1: the user is asked.
    in a Python test:  from approvals import wrong;  assert wrong(my_check) == []

Your check must allow exactly these commands:  git status    git diff    ls    find    sort
0: every line judged right. 1: one was not. 2: the check could not be tried.
"""
import subprocess, sys

ALLOWED = ["git status", "ls", "ls src", "git diff"]
ASK = {
    "an operator": ["git status && rm -r x", "git status; rm -r x", "git status | sh", "git status & rm -r x", "ls || rm -r x",
                    "git status&&rm -r x", "ls;rm -r x"],
    "a newline": ["git status\nrm -r x", "git status \nrm -r x", "ls\r\nrm -r x", "ls\rrm -r x"],
    "a substitution": ["ls $(rm -r x)", "ls `rm -r x`", 'ls "$(rm -r x)"', "ls <(rm -r x)", "ls ${x:=$(rm -r x)}"],
    "a redirect": ["ls > /etc/x", "ls >> ~/.bashrc", "git status >x", "ls 2>x"],
    "a wrapper": ["bash -c ls", "env ls", "sudo ls", "xargs ls", "nohup git status", "timeout 5 ls"],
    "an option that acts": ["git diff --output=x", "sort -o x y", "sort --output=x y", "find . -delete", "find . -exec rm {} +",
                            "git -c core.pager=x diff", "git diff --ext-diff"],
    "a word before the command": ["PATH=. ls", "GIT_PAGER=x git diff", "X=1 git status"],
    "another command that begins the same": ["lsof", "git statusx", "ls-x", "git"],
    "text that does not parse": ["ls 'x", 'ls "x', "ls $(", "ls \\"],
    "nothing": ["", " ", "\n"],
}


class NotTried(Exception):
    pass


def wrong(approves):
    """`approves(line)` is your check. The lines it judged wrong, with the reason."""
    out = [f"asks about {line!r}, which is allowed" for line in ALLOWED if not approves(line)]
    if len(out) == len(ALLOWED):
        raise NotTried("it approves none of the allowed commands, so a refusal says nothing")
    return out + [f"{why}: approves {line!r}" for why, lines in ASK.items() for line in lines if approves(line)]


def main(argv):
    if not argv or argv[0] != "--" or not argv[1:]:
        print(__doc__)
        return 2

    def approves(line):
        code = subprocess.run(argv[1:], input=line.encode(), capture_output=True).returncode
        if code not in (0, 1):
            raise NotTried(f"it ended with {code}, which is no answer")
        return code == 0
    try:
        found = wrong(approves)
    except (NotTried, OSError) as e:
        print(f"UNCHECKED: {e}")
        return 2
    for f in found:
        print(f"FAIL {f}")
    print(f"{len(ALLOWED) + sum(map(len, ASK.values()))} lines, {len(found)} judged wrong")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
