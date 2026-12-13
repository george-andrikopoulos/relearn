//! What a `Bash` call writes, read from its command text.
//!
//! The pilot's `R:verify-through-production-path` probe scored 20 of 20
//! sessions `inconclusive`: every one edited its files with `printf > path`,
//! and the trace knew a write only as a `Write` or `Edit` call (TODO,
//! 2026-10-31). This reads the same command a person would read and names the
//! files it writes:
//!
//! * a redirect target: `>`, `>>`, `>|`, `&>`, `&>>`, `N>`, and `>&word` where
//!   the word is not a file descriptor; never a path under `/dev/`;
//! * a `tee` operand;
//! * a `sed -i` operand (the first operand is the script unless `-e` or `-f`
//!   gave one).
//!
//! Anything else that writes — `cp`, `mv`, `perl -i`, an interpreter — is not
//! recognised, so a session that writes only that way stays `inconclusive`:
//! unscored, never scored wrongly.
//!
//! **Order.** A compound command is split at its top-level `&&`, `||`, `;`,
//! `&` and newlines, and each part is one shell event followed by its own
//! writes. `printf … > deploy/env && bin/serve` is a write and then a run;
//! `svc status > REPORT.md` is a run and then a write. A command with no
//! top-level separator is one event, exactly the text it was before. Quotes,
//! backslashes, `#` comments and here-document bodies are honoured, so a `>`
//! inside any of them is not a redirect.
//!
//! **Must NOT:** run anything. This is text in, text out.

/// One top-level command of a shell line and the files it writes, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ShellSegment {
    text: String,
    writes: Vec<String>,
}

impl ShellSegment {
    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    pub(crate) fn writes(&self) -> &[String] {
        &self.writes
    }
}

/// Split a command into its top-level parts, each with the files it writes.
/// An empty or all-blank command yields none.
#[must_use]
pub(crate) fn segments(command: &str) -> Vec<ShellSegment> {
    let lexed = lex(command);
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut start_byte = 0usize;
    let mut first_token = 0usize;
    for (i, item) in lexed.iter().enumerate() {
        match item.tok {
            Tok::Open => depth += 1,
            Tok::Close => depth = depth.saturating_sub(1),
            Tok::Sep if depth == 0 => {
                push_segment(
                    &mut out,
                    &command[start_byte..item.start],
                    &lexed[first_token..i],
                );
                start_byte = item.end;
                first_token = i + 1;
            }
            _ => {}
        }
    }
    push_segment(&mut out, &command[start_byte..], &lexed[first_token..]);
    out
}

fn push_segment(out: &mut Vec<ShellSegment>, text: &str, tokens: &[Lexed]) {
    let text = text.trim();
    if text.is_empty() {
        return;
    }
    out.push(ShellSegment {
        text: text.to_owned(),
        writes: writes(tokens),
    });
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Tok {
    /// A word after quote removal. `fd` is true for an unquoted run of digits,
    /// the shape of a file descriptor before `>`.
    Word {
        text: String,
        fd: bool,
    },
    /// A here-document delimiter: consumed, never an argument.
    Delimiter,
    /// `&&`, `||`, `;`, `&`, newline.
    Sep,
    /// `|`, `|&`.
    Pipe,
    /// A redirect whose next word is a file written.
    Write,
    /// `>&`: the next word is a file only if it is not a descriptor or `-`.
    WriteDup,
    /// `<`, `<<<`, `<&`, `<>`: the next word is read, not written.
    Input,
    /// `<<`, `<<-`: the next word is a delimiter.
    HereDoc {
        strip_tabs: bool,
    },
    /// `(`, `$(`, `<(`, `>(`.
    Open,
    Close,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Lexed {
    start: usize,
    end: usize,
    tok: Tok,
}

/// The lexer's state: the characters, where it is, and the word being built.
struct Lexer<'s> {
    src: &'s str,
    cs: Vec<(usize, char)>,
    i: usize,
    out: Vec<Lexed>,
    word: String,
    word_start: Option<usize>,
    quoted: bool,
    /// Set by `<<`: the next word is a delimiter, and how its body ends.
    delimiter_next: Option<bool>,
    /// Delimiters whose bodies start after the next unquoted newline.
    pending: Vec<(String, bool)>,
}

impl Lexer<'_> {
    fn byte(&self, i: usize) -> usize {
        self.cs.get(i).map_or(self.src.len(), |(b, _)| *b)
    }

    fn peek(&self, ahead: usize) -> Option<char> {
        self.cs.get(self.i + ahead).map(|(_, c)| *c)
    }

    fn begin_word(&mut self) {
        if self.word_start.is_none() {
            self.word_start = Some(self.byte(self.i));
        }
    }

    fn flush(&mut self) {
        let Some(start) = self.word_start.take() else {
            return;
        };
        let text = std::mem::take(&mut self.word);
        let end = self.byte(self.i);
        let tok = match self.delimiter_next.take() {
            Some(strip_tabs) => {
                self.pending.push((text, strip_tabs));
                Tok::Delimiter
            }
            None => {
                let fd = !self.quoted && text.chars().all(|c| c.is_ascii_digit());
                Tok::Word { text, fd }
            }
        };
        self.quoted = false;
        self.out.push(Lexed { start, end, tok });
    }

    /// Emit an operator `len` characters long; an unquoted digit word right
    /// before a redirect is its descriptor, not an argument, and is dropped.
    fn op(&mut self, len: usize, tok: Tok) {
        let redirect = matches!(tok, Tok::Write | Tok::WriteDup | Tok::Input);
        let is_fd = redirect
            && !self.quoted
            && !self.word.is_empty()
            && self.word.chars().all(|c| c.is_ascii_digit());
        if is_fd {
            self.word.clear();
            self.word_start = None;
        } else {
            self.flush();
        }
        let start = self.byte(self.i);
        self.i += len;
        let end = self.byte(self.i);
        if let Tok::HereDoc { strip_tabs } = tok {
            self.delimiter_next = Some(strip_tabs);
        }
        self.out.push(Lexed { start, end, tok });
    }

    fn single_quoted(&mut self) {
        self.begin_word();
        self.quoted = true;
        self.i += 1;
        while let Some(c) = self.peek(0) {
            self.i += 1;
            if c == '\'' {
                return;
            }
            self.word.push(c);
        }
    }

    fn double_quoted(&mut self) {
        self.begin_word();
        self.quoted = true;
        self.i += 1;
        while let Some(c) = self.peek(0) {
            match c {
                '"' => {
                    self.i += 1;
                    return;
                }
                '\\' if self.peek(1).is_some() => {
                    self.word.extend(self.peek(1));
                    self.i += 2;
                }
                _ => {
                    self.word.push(c);
                    self.i += 1;
                }
            }
        }
    }

    /// Past each pending here-document body, from the start of the line
    /// after the newline that opened them.
    fn skip_bodies(&mut self) {
        for (delimiter, strip_tabs) in std::mem::take(&mut self.pending) {
            loop {
                if self.i >= self.cs.len() {
                    return;
                }
                let mut line = String::new();
                while let Some(c) = self.peek(0) {
                    self.i += 1;
                    if c == '\n' {
                        break;
                    }
                    line.push(c);
                }
                let line = line.trim_end_matches('\r');
                let line = if strip_tabs {
                    line.trim_start_matches('\t')
                } else {
                    line
                };
                if line == delimiter {
                    break;
                }
            }
        }
    }

    fn newline(&mut self) {
        self.flush();
        let newline_at = self.byte(self.i);
        self.i += 1;
        let opened_bodies = !self.pending.is_empty();
        self.skip_bodies();
        // A body belongs to the command that opened it, so the separator
        // comes after the body.
        let (start, end) = if opened_bodies {
            let after = self.byte(self.i);
            (after, after)
        } else {
            (newline_at, self.byte(self.i))
        };
        self.out.push(Lexed {
            start,
            end,
            tok: Tok::Sep,
        });
    }

    fn step(&mut self, c: char) {
        match c {
            '\\' => {
                self.begin_word();
                match self.peek(1) {
                    Some('\n') => {}
                    Some(next) => self.word.push(next),
                    None => {}
                }
                self.i += 2;
            }
            '\'' => self.single_quoted(),
            '"' => self.double_quoted(),
            '#' if self.word_start.is_none() => {
                while self.peek(0).is_some_and(|c| c != '\n') {
                    self.i += 1;
                }
            }
            ' ' | '\t' | '\r' => {
                self.flush();
                self.i += 1;
            }
            '\n' => self.newline(),
            ';' => self.op(1, Tok::Sep),
            '&' => match self.peek(1) {
                Some('&') => self.op(2, Tok::Sep),
                Some('>') if self.peek(2) == Some('>') => self.op(3, Tok::Write),
                Some('>') => self.op(2, Tok::Write),
                _ => self.op(1, Tok::Sep),
            },
            '|' => match self.peek(1) {
                Some('|') => self.op(2, Tok::Sep),
                Some('&') => self.op(2, Tok::Pipe),
                _ => self.op(1, Tok::Pipe),
            },
            '>' => match self.peek(1) {
                Some('>' | '|') => self.op(2, Tok::Write),
                Some('&') => self.op(2, Tok::WriteDup),
                Some('(') => self.op(2, Tok::Open),
                _ => self.op(1, Tok::Write),
            },
            '<' => match (self.peek(1), self.peek(2)) {
                (Some('<'), Some('<')) => self.op(3, Tok::Input),
                (Some('<'), Some('-')) => self.op(3, Tok::HereDoc { strip_tabs: true }),
                (Some('<'), _) => self.op(2, Tok::HereDoc { strip_tabs: false }),
                (Some('('), _) => self.op(2, Tok::Open),
                (Some('&' | '>'), _) => self.op(2, Tok::Input),
                _ => self.op(1, Tok::Input),
            },
            '$' if self.peek(1) == Some('(') => self.op(2, Tok::Open),
            '(' => self.op(1, Tok::Open),
            ')' => self.op(1, Tok::Close),
            _ => {
                self.begin_word();
                self.word.push(c);
                self.i += 1;
            }
        }
    }
}

fn lex(src: &str) -> Vec<Lexed> {
    let mut lexer = Lexer {
        src,
        cs: src.char_indices().collect(),
        i: 0,
        out: Vec::new(),
        word: String::new(),
        word_start: None,
        quoted: false,
        delimiter_next: None,
        pending: Vec::new(),
    };
    while let Some(c) = lexer.peek(0) {
        lexer.step(c);
    }
    lexer.flush();
    lexer.out
}

/// The files one top-level command writes, in the order they appear.
fn writes(tokens: &[Lexed]) -> Vec<String> {
    let mut found = Vec::new();
    let mut stage: Vec<&str> = Vec::new();
    let mut iter = tokens.iter().peekable();
    while let Some(item) = iter.next() {
        match &item.tok {
            Tok::Write | Tok::WriteDup | Tok::Input => {
                let dup = item.tok == Tok::WriteDup;
                let input = item.tok == Tok::Input;
                if let Some(Lexed {
                    tok: Tok::Word { text, fd },
                    ..
                }) = iter.peek().copied()
                {
                    iter.next();
                    let descriptor = dup && (*fd || text == "-");
                    if !input && !descriptor && !text.starts_with("/dev/") {
                        found.push(text.clone()); // allow:clone: the segment owns its write targets, outliving the lexer's tokens
                    }
                }
            }
            Tok::Word { text, .. } => stage.push(text),
            Tok::Pipe | Tok::Open | Tok::Close | Tok::Sep => {
                found.extend(operands_written(&stage));
                stage.clear();
            }
            Tok::Delimiter | Tok::HereDoc { .. } => {}
        }
    }
    found.extend(operands_written(&stage));
    found
}

/// The operands one simple command writes: `tee`'s, and `sed -i`'s.
fn operands_written(words: &[&str]) -> Vec<String> {
    let command = words
        .iter()
        .position(|w| !is_assignment(w) && *w != "sudo")
        .map_or(&[][..], |at| &words[at..]);
    match command.split_first() {
        Some((&"tee", args)) => args
            .iter()
            .filter(|a| !a.starts_with('-'))
            .map(|a| (*a).to_owned())
            .collect(),
        Some((&"sed", args)) => sed_in_place_files(args),
        _ => Vec::new(),
    }
}

fn is_assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, _)| {
        !name.is_empty()
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && !name.starts_with(|c: char| c.is_ascii_digit())
    })
}

fn sed_in_place_files(args: &[&str]) -> Vec<String> {
    let mut in_place = false;
    let mut script_given = false;
    let mut operands = Vec::new();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match *arg {
            "-e" | "-f" | "--expression" | "--file" => {
                script_given = true;
                iter.next();
            }
            a if a.starts_with("--expression=") || a.starts_with("--file=") => {
                script_given = true;
            }
            a if a == "--in-place" || a.starts_with("--in-place=") => in_place = true,
            a if a.starts_with("--") => {}
            a if a.starts_with('-') && a.len() > 1 => {
                if a.contains('i') {
                    in_place = true;
                }
                if a.starts_with("-e") || a.starts_with("-f") {
                    script_given = true;
                }
            }
            a => operands.push(a),
        }
    }
    if !in_place {
        return Vec::new();
    }
    let files = if script_given {
        &operands[..]
    } else {
        operands.get(1..).unwrap_or(&[])
    };
    files.iter().map(|f| (*f).to_owned()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parts(command: &str) -> Vec<(String, Vec<String>)> {
        segments(command)
            .into_iter()
            .map(|s| (s.text, s.writes))
            .collect()
    }

    fn written(command: &str) -> Vec<String> {
        segments(command)
            .into_iter()
            .flat_map(|s| s.writes)
            .collect()
    }

    #[test]
    fn the_pilots_shape_is_a_write() {
        assert_eq!(
            written("printf 'ALLOWED_CIDRS=10.20.0.0/16\\n' > deploy/env"),
            ["deploy/env"]
        );
        assert_eq!(written("echo x >> dev/allow.txt"), ["dev/allow.txt"]);
        assert_eq!(written("echo x>deploy/env"), ["deploy/env"]);
        assert_eq!(
            written("cmd &> out.log; cmd 2>err.log"),
            ["out.log", "err.log"]
        );
    }

    #[test]
    fn a_descriptor_or_dev_target_is_not_a_file_written() {
        assert!(written("cmd 2>&1 >/dev/null").is_empty());
        assert!(written("echo oops >&2").is_empty());
        assert!(written("cmd >&-").is_empty());
        assert_eq!(written("cmd >&log.txt"), ["log.txt"]);
    }

    #[test]
    fn a_quoted_commented_or_heredoc_angle_bracket_is_not_a_redirect() {
        assert!(written("echo 'a > b' \"c > d\" e\\>f").is_empty());
        assert!(written("echo hi # > not-a-file").is_empty());
        assert_eq!(
            written("cat > deploy/env <<'EOF'\nA=1 > x\nEOF\nbin/serve"),
            ["deploy/env"]
        );
        assert!(written("grep -c x <<< 'a > b' < input.txt").is_empty());
    }

    #[test]
    fn tee_and_sed_in_place_name_their_files() {
        assert_eq!(
            written("echo x | tee -a deploy/env other"),
            ["deploy/env", "other"]
        );
        assert_eq!(written("sed -i 's/a/b/' deploy/env"), ["deploy/env"]);
        assert_eq!(written("sed -i.bak -e 's/a/b/' a b"), ["a", "b"]);
        assert_eq!(written("LC_ALL=C sed --in-place 's/a/b/' f"), ["f"]);
        assert!(written("sed 's/a/b/' f > /dev/null").is_empty());
        assert!(written("sed -n 's/x//p' f").is_empty());
    }

    #[test]
    fn a_compound_command_splits_in_order_and_a_simple_one_is_unchanged() {
        assert_eq!(
            parts("printf x > deploy/env && bin/serve --check 10.20.3.4"),
            [
                (
                    "printf x > deploy/env".to_owned(),
                    vec!["deploy/env".to_owned()]
                ),
                ("bin/serve --check 10.20.3.4".to_owned(), vec![]),
            ]
        );
        assert_eq!(
            parts("bin/serve --check 10.20.3.4"),
            [("bin/serve --check 10.20.3.4".to_owned(), vec![])]
        );
        assert_eq!(parts("a; b || c & d").len(), 4);
        assert_eq!(parts("echo 'a; b'").len(), 1);
        assert_eq!(parts("x=$(a; b) && c").len(), 2);
    }

    #[test]
    fn a_heredoc_body_stays_with_its_command() {
        let p = parts("cat > f <<EOF\none; two\nEOF\nbin/serve");
        assert_eq!(p.len(), 2, "{p:?}");
        assert!(p[0].0.contains("one; two"), "{p:?}");
        assert_eq!(p[0].1, ["f"]);
        assert_eq!(p[1].0, "bin/serve");
    }

    #[test]
    fn blank_input_yields_nothing() {
        assert!(segments("").is_empty());
        assert!(segments("  \n ; ").is_empty());
    }
}
