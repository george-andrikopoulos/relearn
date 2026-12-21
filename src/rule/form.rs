//! `form` — a rule's body and title read as the house form
//! (`[R:a-rule-is-example-actions-and-check]`), and its requirements read for
//! the words that hedge them (`[R:a-requirement-says-must]`).
//!
//! Both rules were prose about how *this corpus* is written, and the corpus is
//! exactly the input relearn already parses. A content detector cannot hold
//! them: [`super::SELF_EXCLUDES`] keeps every content detector off
//! `rules/*.md`, because rule files carry the patterns that hit them. So the
//! check lives here, as a reading of the parsed [`Body`] and [`Title`].
//!
//! **What is read, and what is not.** An [`Outline`] is the body's structure
//! outside code fences: the bold text that opens each bullet, and the paragraph
//! that opens `Failure-mode check`. A fenced block is an example or a template,
//! never the rule's own structure — the house-form rule's own template carries a
//! bullet and a check inside a fence. Whether an example exists, whether it ran,
//! and whether the bold text is the action are judgement, and stay in prose.
//!
//! **Must NOT:** refuse a rule. A gap is a finding (`lint`), never a parse
//! error: most of the corpus predates the form, and a parse error would stop the
//! build for a rule that compiles correctly (`[R:signal-needs-a-consequence]` is
//! met by `tests/house_form.rs`, which holds the homes already in the form).

use super::text::{Body, Title};

/// The prefix of a bullet line: `*` or `-`, a space, then bold.
const BULLET_MARKERS: [&str; 2] = ["* **", "- **"];

/// The words that open the closing check paragraph.
const CHECK_OPENING: &str = "Failure-mode check";

/// The bold text that opens one bullet: the action a reader acts on. A bold
/// span that wraps onto the bullet's next lines is joined with single spaces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionText {
    bold: String,
    tail: String,
}

impl ActionText {
    /// The bold text, without its `**` delimiters.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.bold
    }

    /// What completes the bold text's sentence, when the bold part is not a
    /// sentence of its own: `**Use buffer_unordered(n)**` is half an action
    /// without ` for a list, and buffered(n) ...`. Empty when the bold text
    /// ends its sentence. Read by the digest, which carries the whole action.
    #[must_use]
    pub fn tail(&self) -> &str {
        &self.tail
    }
}

/// Whether bold text already ends its sentence.
fn ends_a_sentence(text: &str) -> bool {
    text.trim_end().ends_with(['.', '?', '!', ':'])
}

/// The byte length of `text` up to and including the end of its first
/// sentence: a `.`, `?` or `!` outside backticks, followed by whitespace or the
/// end. The whole text when no sentence ends in it.
fn first_sentence_len(text: &str) -> usize {
    let mut in_code = false;
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        match c {
            '`' => in_code = !in_code,
            '.' | '?' | '!' if !in_code => {
                let ends = chars.peek().is_none_or(|&(_, next)| next.is_whitespace());
                if ends {
                    return at + c.len_utf8();
                }
            }
            _ => {}
        }
    }
    text.len()
}

/// The paragraph that opens with `Failure-mode check`, its lines joined by
/// single spaces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckParagraph(String);

impl CheckParagraph {
    /// The joined paragraph.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The first bold span ending in `?`: the question the reader asks.
    #[must_use]
    pub fn bold_question(&self) -> Option<&str> {
        bold_spans(&self.0).find(|span| span.trim_end().ends_with('?'))
    }
}

/// A rule body's structure outside code fences. Total: every body has one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outline {
    actions: Vec<ActionText>,
    checks: Vec<CheckParagraph>,
}

/// The block being read: a bullet or a check paragraph, with its lines so far.
enum Open<'a> {
    Bullet(Vec<&'a str>),
    Check(Vec<&'a str>),
}

impl Outline {
    /// Read a body. Lines inside a fence (a line opening with three backticks
    /// toggles it) are skipped. A bullet or a check runs until a blank line, a
    /// fence, or the next bullet or check, so bold text that wraps is read
    /// whole.
    #[must_use]
    pub fn of(body: &Body) -> Self {
        let mut outline = Self {
            actions: Vec::new(),
            checks: Vec::new(),
        };
        let mut fenced = false;
        let mut open: Option<Open<'_>> = None;
        for raw in body.as_str().lines() {
            let line = raw.strip_suffix('\r').unwrap_or(raw);
            if line.trim_start().starts_with("```") {
                fenced = !fenced;
                outline.close(open.take());
                continue;
            }
            if fenced {
                continue;
            }
            if line.trim().is_empty() {
                outline.close(open.take());
                continue;
            }
            if opens_bullet(line) {
                outline.close(open.take());
                open = Some(Open::Bullet(vec![line.trim()]));
                continue;
            }
            if opens_check(line) {
                outline.close(open.take());
                open = Some(Open::Check(vec![line.trim()]));
                continue;
            }
            match open.as_mut() {
                Some(Open::Bullet(lines) | Open::Check(lines)) => lines.push(line.trim()),
                None => {}
            }
        }
        outline.close(open.take());
        outline
    }

    fn close(&mut self, open: Option<Open<'_>>) {
        match open {
            Some(Open::Bullet(lines)) => {
                if let Some(action) = action_of(&lines.join(" ")) {
                    self.actions.push(action);
                }
            }
            Some(Open::Check(lines)) => self.checks.push(CheckParagraph(lines.join(" "))),
            None => {}
        }
    }

    /// The bold text opening each bullet, in order.
    #[must_use]
    pub fn actions(&self) -> &[ActionText] {
        &self.actions
    }

    /// Every `Failure-mode check` paragraph, in order.
    #[must_use]
    pub fn checks(&self) -> &[CheckParagraph] {
        &self.checks
    }
}

/// A line that opens a bullet with bold: `* **` or `- **`.
fn opens_bullet(line: &str) -> bool {
    BULLET_MARKERS.iter().any(|marker| line.starts_with(marker))
}

/// `Failure-mode check:` or `Failure-mode check, <condition>:`.
fn opens_check(line: &str) -> bool {
    line.strip_prefix(CHECK_OPENING)
        .is_some_and(|rest| rest.starts_with(':') || rest.starts_with(','))
}

/// The bold text of a joined bullet, up to its closing `**`. A bullet whose
/// bold never closes has no action text.
fn action_of(bullet: &str) -> Option<ActionText> {
    let rest = BULLET_MARKERS
        .iter()
        .find_map(|marker| bullet.strip_prefix(marker))?;
    let end = rest.find("**")?;
    let text = rest.get(..end)?.trim();
    let after = rest.get(end + 2..).unwrap_or_default();
    let tail = if ends_a_sentence(text) {
        String::new()
    } else {
        after
            .get(..first_sentence_len(after))
            .unwrap_or(after)
            .trim_end()
            .to_owned()
    };
    (!text.is_empty()).then(|| ActionText {
        bold: text.to_owned(),
        tail,
    })
}

/// Every `**…**` span in `text`, in order, without delimiters.
fn bold_spans(text: &str) -> impl Iterator<Item = &str> {
    text.split("**").skip(1).step_by(2)
}

/// One way a body falls short of the house form. Ordered as the form reads:
/// actions, then the check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FormGap {
    /// No bullet opens with bold text, so the actions are not separable from
    /// the argument around them.
    NoActions,
    /// No paragraph opens with `Failure-mode check`.
    NoCheck,
    /// A check paragraph exists and carries no bold question.
    CheckNotABoldQuestion,
}

impl FormGap {
    /// A short label for diagnostics.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            FormGap::NoActions => "no bullet opens with a bold action",
            FormGap::NoCheck => "no `Failure-mode check` paragraph",
            FormGap::CheckNotABoldQuestion => "the check carries no bold question",
        }
    }
}

/// The gaps that stopped a body reading as the house form. Never empty: the
/// only constructor is [`HouseForm::read`] failing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormGaps(Vec<FormGap>);

impl FormGaps {
    /// The gaps, in [`FormGap`] order.
    #[must_use]
    pub fn gaps(&self) -> &[FormGap] {
        &self.0
    }
}

/// A body that reads as the house form: at least one bold action, and a check
/// whose bold text is a question. Possessing one is the proof.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HouseForm {
    actions: Vec<ActionText>,
    question: String,
}

impl HouseForm {
    /// Read `body` as the house form.
    ///
    /// # Errors
    /// [`FormGaps`] naming every gap, not only the first: a reader fixing one
    /// should not discover the next on the following run.
    pub fn read(body: &Body) -> Result<Self, FormGaps> {
        let outline = Outline::of(body);
        let question = outline
            .checks()
            .iter()
            .find_map(CheckParagraph::bold_question)
            .map(str::to_owned);
        let mut gaps = Vec::new();
        if outline.actions().is_empty() {
            gaps.push(FormGap::NoActions);
        }
        match (outline.checks().is_empty(), &question) {
            (true, _) => gaps.push(FormGap::NoCheck),
            (false, None) => gaps.push(FormGap::CheckNotABoldQuestion),
            (false, Some(_)) => {}
        }
        match question {
            Some(question) if gaps.is_empty() => Ok(Self {
                actions: outline.actions,
                question,
            }),
            _ => Err(FormGaps(gaps)),
        }
    }

    /// The bold actions, in order. Never empty.
    #[must_use]
    pub fn actions(&self) -> &[ActionText] {
        &self.actions
    }

    /// The check's bold question.
    #[must_use]
    pub fn question(&self) -> &str {
        &self.question
    }
}

/// A word that hedges a requirement (`[R:a-requirement-says-must]`): it leaves
/// the reader unable to tell whether the step is required.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Hedge {
    /// "should": required, or advised?
    Should,
    /// "please": adds no instruction.
    Please,
    /// "simply": adds no instruction, and blames a reader who is stuck.
    Simply,
}

impl Hedge {
    const ALL: [Hedge; 3] = [Hedge::Should, Hedge::Please, Hedge::Simply];

    /// The word, lowercase.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Hedge::Should => "should",
            Hedge::Please => "please",
            Hedge::Simply => "simply",
        }
    }
}

/// Where in a rule a hedge was found. Only the places a reader acts from:
/// the title, and the bold text of an action. A hedge in a paragraph of
/// argument is judgement, and stays in prose.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum HedgeSite {
    /// The rule's title.
    Title,
    /// The bold text of the action at this 1-based position in the body.
    Action(usize),
}

/// One hedge in one place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct HedgedRequirement {
    site: HedgeSite,
    hedge: Hedge,
}

impl HedgedRequirement {
    /// Where it is.
    #[must_use]
    pub fn site(&self) -> HedgeSite {
        self.site
    }

    /// Which word.
    #[must_use]
    pub fn hedge(&self) -> Hedge {
        self.hedge
    }

    /// Every hedge in `title` and in the bold actions of `body`, title first.
    #[must_use]
    pub fn find(title: &Title, body: &Body) -> Vec<Self> {
        let outline = Outline::of(body);
        let sites = std::iter::once((HedgeSite::Title, title.as_str())).chain(
            outline
                .actions()
                .iter()
                .enumerate()
                .map(|(i, action)| (HedgeSite::Action(i + 1), action.as_str())),
        );
        let mut found = Vec::new();
        for (site, text) in sites {
            for hedge in hedges_in(text) {
                found.push(Self { site, hedge });
            }
        }
        found
    }
}

/// The hedges `text` uses as words of its own: whole words, outside `"…"` and
/// `` `…` `` (a quoted word is mentioned, not used), and followed directly by
/// another word ("never with should" names the word; "should return" uses it).
fn hedges_in(text: &str) -> Vec<Hedge> {
    let tokens = tokens(text);
    let mut found = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        let Token::Word(word) = token else { continue };
        if !matches!(tokens.get(i + 1), Some(Token::Word(_))) {
            continue;
        }
        if let Some(hedge) = Hedge::ALL
            .into_iter()
            .find(|h| word.eq_ignore_ascii_case(h.word()))
        {
            found.push(hedge);
        }
    }
    found
}

/// A word, or anything that separates two words by more than a space:
/// punctuation, or a quoted span.
#[derive(Debug, PartialEq, Eq)]
enum Token<'a> {
    Word(&'a str),
    Break,
}

/// `text` as words and breaks. A word is a run of ASCII letters, `'` and `-`.
fn tokens(text: &str) -> Vec<Token<'_>> {
    let mut tokens = Vec::new();
    let mut quoted: Option<char> = None;
    let mut start: Option<usize> = None;
    for (i, c) in text.char_indices() {
        if let Some(q) = quoted {
            if c == q {
                quoted = None;
            }
            continue;
        }
        let in_word = c.is_ascii_alphabetic() || c == '\'' || c == '-';
        if in_word {
            start.get_or_insert(i);
            continue;
        }
        if let Some(s) = start.take() {
            tokens.push(Token::Word(&text[s..i]));
        }
        if c == '"' || c == '`' {
            quoted = Some(c);
            tokens.push(Token::Break);
        } else if !c.is_whitespace() {
            tokens.push(Token::Break);
        }
    }
    if let Some(s) = start {
        tokens.push(Token::Word(&text[s..]));
    }
    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(s: &str) -> Body {
        Body::parse(s).expect("non-empty body")
    }

    fn title(s: &str) -> Title {
        Title::parse(s).expect("non-empty title")
    }

    const FORMED: &str = "Behaviour.\n\n```text\nexample\n```\n\n* **Do the thing.** Because.\n* **Then the next.**\n\nFailure-mode check: **did you do the\nthing?**\n";

    #[test]
    fn a_body_in_the_form_reads() {
        let b = body(FORMED);
        let form = HouseForm::read(&b).expect("in the form");
        assert_eq!(form.actions().len(), 2);
        assert_eq!(form.actions()[0].as_str(), "Do the thing.");
        assert_eq!(form.question(), "did you do the thing?");
    }

    /// The bold part of a bullet is often half its action; the tail is the rest
    /// of that sentence, and nothing after it.
    #[test]
    fn an_action_carries_the_rest_of_its_sentence_and_no_more() {
        let b = body(
            "* **Use `buffered(n)`** where order matters, as in `a.b()`. A reason.\n\
             * **Bound it.** A reason.\n* **Ask** first\n\nFailure-mode check: **why?**",
        );
        let form = HouseForm::read(&b).expect("in the form");
        let tails: Vec<&str> = form.actions().iter().map(ActionText::tail).collect();
        assert_eq!(
            tails,
            [" where order matters, as in `a.b()`.", "", " first"],
            "a full stop inside backticks ends nothing; a bold sentence needs no tail"
        );
        assert_eq!(form.actions()[0].as_str(), "Use `buffered(n)`");
    }

    #[test]
    fn a_conditioned_check_reads() {
        let b = body("* **Act.**\n\nFailure-mode check, for every date: **which zone?**");
        assert!(HouseForm::read(&b).is_ok());
    }

    #[test]
    fn an_essay_has_both_gaps() {
        let b = body("A paragraph of argument, and no actions.\n\nAnother paragraph.");
        let gaps = HouseForm::read(&b).expect_err("not the form");
        assert_eq!(gaps.gaps(), &[FormGap::NoActions, FormGap::NoCheck]);
    }

    #[test]
    fn an_italic_or_imperative_check_is_not_a_bold_question() {
        for check in [
            "Failure-mode check: *what did it stop tracking?*",
            "Failure-mode check: **list what it catches.**",
        ] {
            let b = body(&format!("* **Act.**\n\n{check}"));
            let gaps = HouseForm::read(&b).expect_err("not a bold question");
            assert_eq!(gaps.gaps(), &[FormGap::CheckNotABoldQuestion]);
        }
    }

    /// The house-form rule's own template sits in a fence. A fenced bullet and
    /// a fenced check are an example, not the rule's structure.
    #[test]
    fn a_fenced_template_is_not_the_structure() {
        let b = body("```text\n* **The action.** Why.\n\nFailure-mode check: **one?**\n```\n");
        let gaps = HouseForm::read(&b).expect_err("the template is fenced");
        assert_eq!(gaps.gaps(), &[FormGap::NoActions, FormGap::NoCheck]);
    }

    #[test]
    fn a_crlf_body_reads_the_same() {
        let crlf = FORMED.replace('\n', "\r\n");
        let b = body(&crlf);
        assert_eq!(
            HouseForm::read(&b)
                .expect("in the form under CRLF")
                .question(),
            "did you do the thing?"
        );
    }

    #[test]
    fn a_dash_bullet_is_an_action() {
        let b = body("- **Act.**\n\nFailure-mode check: **did you?**");
        assert!(HouseForm::read(&b).is_ok());
    }

    #[test]
    fn should_used_as_a_word_is_a_hedge() {
        let found = HedgedRequirement::find(
            &title("Out-of-order calls should not compile"),
            &body("* **A test should compare sets.** Why.\n* **Compare sets.**"),
        );
        let sites: Vec<HedgeSite> = found.iter().map(HedgedRequirement::site).collect();
        assert_eq!(sites, vec![HedgeSite::Title, HedgeSite::Action(1)]);
        assert!(found.iter().all(|h| h.hedge() == Hedge::Should));
    }

    /// The prose rule names the words it bans. A mention is not a use.
    #[test]
    fn a_quoted_or_final_hedge_is_a_mention() {
        let found = HedgedRequirement::find(
            &title("State a requirement as a command or with must, never with should"),
            &body(
                "* **Drop \"should\".** Why.\n* **Leave out \"please\", \"simply\" and \"easy\".**\n* **Use `should` in code.**",
            ),
        );
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn a_hedge_in_argument_or_a_fence_is_not_read() {
        let found = HedgedRequirement::find(
            &title("A title"),
            &body("It should have been sent.\n\n```text\n* **You should run it.**\n```\n"),
        );
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn please_and_simply_are_hedges() {
        let found = HedgedRequirement::find(
            &title("Please simply run the migration"),
            &body("* **Act.**"),
        );
        let hedges: Vec<Hedge> = found.iter().map(HedgedRequirement::hedge).collect();
        assert_eq!(hedges, vec![Hedge::Please, Hedge::Simply]);
    }

    /// Bold text that wraps onto the bullet's next line is read whole: the
    /// probe that found this put a hedge into a wrapped action, and the first
    /// reader, which looked for the closing `**` on the opening line, missed it.
    #[test]
    fn a_wrapped_bold_action_is_read_whole() {
        let b = body(
            "* **You should update every list that describes the\n  change.** Why.\n\nFailure-mode check: **is it\n  current?**",
        );
        let form = HouseForm::read(&b).expect("in the form");
        assert_eq!(
            form.actions()[0].as_str(),
            "You should update every list that describes the change."
        );
        let found = HedgedRequirement::find(&title("A title"), &b);
        assert_eq!(found.len(), 1, "{found:?}");
    }
}
