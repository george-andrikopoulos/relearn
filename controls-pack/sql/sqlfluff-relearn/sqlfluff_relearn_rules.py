"""SQL mistakes that parse, run and give a plausible wrong answer. One class per check, named by relearn rule."""
from collections.abc import Iterator

from sqlfluff.core.parser import BaseSegment
from sqlfluff.core.rules import BaseRule, LintResult, RuleContext
from sqlfluff.core.rules.crawlers import SegmentSeekerCrawler

NESTED = ("select_statement", "set_expression", "with_compound_statement")


def words(seg: BaseSegment) -> str:
    """The code of a segment in capitals, with one space between its parts and no comments."""
    return " ".join(s.raw.upper() for s in seg.raw_segments if s.is_code)


def here(seg: BaseSegment, *kinds: str) -> Iterator[BaseSegment]:
    """Segments of these kinds that belong to this SELECT and not to one nested in it."""
    return seg.recursive_crawl(*kinds, recurse_into=False, no_recursive_seg_type=list(NESTED), allow_self=False)


def parts(seg: BaseSegment, *kinds: str) -> Iterator[BaseSegment]:
    return seg.recursive_crawl(*kinds, recurse_into=True, no_recursive_seg_type=list(NESTED), allow_self=False)


def unread(context: RuleContext) -> bool:
    """Part of the statement, or the text right after it, did not parse: a clause that seems to be missing may be there."""
    seg = context.segment
    if next(seg.recursive_crawl("unparsable"), None) is not None:
        return True
    last = next((r for r in reversed(seg.raw_segments) if r.is_code), None)
    if not context.parent_stack or last is None:
        return False
    root = context.parent_stack[0]
    lost = {id(r) for u in root.recursive_crawl("unparsable") for r in u.raw_segments}
    if not lost:
        return False
    code = [r for r in root.raw_segments if r.is_code]
    after = next((i + 1 for i, r in enumerate(code) if r is last), len(code))
    return after < len(code) and id(code[after]) in lost


def bare(raw: str) -> str:
    return raw.strip('"`[]').upper()


def table_name(from_element: BaseSegment) -> str | None:
    alias = next(here(from_element, "alias_expression"), None)
    if alias is not None:
        names = [s for s in alias.raw_segments if s.is_code and s.raw.upper() != "AS"]
        return bare(names[0].raw) if names else None
    table = next(here(from_element, "table_reference"), None)
    return bare(table.raw.split(".")[-1]) if table is not None else None


class Rule_Relearn_RL01(BaseRule):
    """R:not-in-with-a-null-matches-nothing. NOT IN (SELECT ...) finds nothing once the list holds a null."""

    name = "relearn.not_in_select"
    groups = ("all", "relearn")
    crawl_behaviour = SegmentSeekerCrawler({"expression"})

    def _eval(self, context: RuleContext) -> list[LintResult] | None:
        code = [s for s in context.segment.segments if s.is_code]
        for a, b, c in zip(code, code[1:], code[2:]):
            if a.raw.upper() == "NOT" and b.raw.upper() == "IN" and words(c).replace("( ", "").startswith(("SELECT", "WITH")):
                return [LintResult(anchor=b, description="NOT IN (SELECT ...): write NOT EXISTS, which a null cannot empty.")]
        return None


class Rule_Relearn_RL02(BaseRule):
    """R:an-outer-join-is-undone-by-where. A WHERE on the right table drops the rows the LEFT JOIN kept."""

    name = "relearn.left_join_undone"
    groups = ("all", "relearn")
    crawl_behaviour = SegmentSeekerCrawler({"select_statement"})

    def _eval(self, context: RuleContext) -> list[LintResult] | None:
        select = context.segment
        right = set()
        for join in parts(select, "join_clause"):
            if words(join).startswith("LEFT"):
                element = next(here(join, "from_expression_element"), None)
                name = table_name(element) if element is not None else None
                if name:
                    right.add(name)
        where = next(here(select, "where_clause"), None)
        if not right or where is None:
            return None
        found = []
        top = next(here(where, "expression"), None)
        for term in terms(top) if top is not None else ():
            text = " ".join(s.raw.upper() for s in term)
            if any(k in f" {text} " for k in (" IS ", " OR ", "COALESCE", "IFNULL", " EXISTS ")):
                continue
            for seg in term:
                for ref in ([seg] if seg.is_type("column_reference") else parts(seg, "column_reference")):
                    pieces = ref.raw.split(".")
                    if len(pieces) > 1 and bare(pieces[-2]) in right:
                        found.append(LintResult(anchor=ref, description=f"{ref.raw} is null for a row with no match, so WHERE drops it: move this to ON, or write JOIN."))
        return found or None


def terms(expression: BaseSegment) -> Iterator[list[BaseSegment]]:
    """The conditions joined by AND at the top of an expression."""
    now: list[BaseSegment] = []
    between = False
    for seg in expression.segments:
        if not seg.is_code:
            continue
        word = seg.raw.upper()
        if word == "BETWEEN":
            between = True
        if word == "AND" and not between:
            yield now
            now = []
        else:
            between = between and word != "AND"
            now.append(seg)
    yield now


class Rule_Relearn_RL03(BaseRule):
    """R:an-aggregate-over-nothing-is-null. A total with no GROUP BY is null when nothing matched."""

    name = "relearn.sum_of_nothing"
    groups = ("all", "relearn")
    crawl_behaviour = SegmentSeekerCrawler({"select_statement"})

    def _eval(self, context: RuleContext) -> list[LintResult] | None:
        select = context.segment
        if next(here(select, "groupby_clause"), None) is not None:
            return None
        clause = next(here(select, "select_clause"), None)
        found = []
        for element in here(clause, "select_clause_element") if clause is not None else ():
            if any(k in words(element) for k in ("COALESCE", "IFNULL", "OVER (")):
                continue
            for call in parts(element, "function"):
                if words(call).startswith(("SUM (", "TOTAL (")):
                    found.append(LintResult(anchor=call, description="null when nothing matched, and total() is a float: coalesce(sum(x), 0)."))
        return found or None


class Rule_Relearn_RL04(BaseRule):
    """R:replace-is-a-delete."""

    name = "relearn.replace"
    groups = ("all", "relearn")
    crawl_behaviour = SegmentSeekerCrawler({"insert_statement", "replace_statement", "unparsable"})

    def _eval(self, context: RuleContext) -> list[LintResult] | None:
        text = words(context.segment)
        if text.startswith(("INSERT OR REPLACE", "INSERT OR IGNORE", "REPLACE INTO", "INSERT IGNORE")):
            return [LintResult(anchor=context.segment, description="this deletes or skips a row in silence: ON CONFLICT (key) DO UPDATE, or DO NOTHING.")]
        return None


class Rule_Relearn_RL05(BaseRule):
    """R:a-join-multiplies-before-it-sums. A sum over two or more joined tables counts a row more than once."""

    name = "relearn.sum_over_joins"
    groups = ("all", "relearn")
    crawl_behaviour = SegmentSeekerCrawler({"select_statement"})

    def _eval(self, context: RuleContext) -> list[LintResult] | None:
        select = context.segment
        tables = 0
        for join in parts(select, "join_clause"):
            element = next(here(join, "from_expression_element"), None)
            if element is not None and next(element.recursive_crawl("select_statement"), None) is None:
                tables += 1
        clause = next(here(select, "select_clause"), None)
        if tables < 2 or clause is None:
            return None
        found = []
        for call in parts(clause, "function"):
            text = words(call)
            if text.startswith(("SUM (", "AVG (", "COUNT (")) and "DISTINCT" not in text or text.startswith("SUM ( DISTINCT"):
                found.append(LintResult(anchor=call, description="two joins before this total: sum each child in its own subquery."))
        return found or None


class Rule_Relearn_RL06(BaseRule):
    """R:rows-have-no-order-unless-asked. A page needs an order that no two rows share, and a key, not an offset."""

    name = "relearn.page_order"
    groups = ("all", "relearn")
    crawl_behaviour = SegmentSeekerCrawler({"select_statement"})
    config_keywords = ["unique_columns"]
    unique_columns: str

    def _eval(self, context: RuleContext) -> list[LintResult] | None:
        select = context.segment
        limit = next(here(select, "limit_clause", "fetch_clause", "offset_clause"), None)
        if limit is None:
            return None
        found = []
        if " OFFSET " in f" {words(limit)} " or next(here(select, "offset_clause"), None) is not None:
            found.append(LintResult(anchor=limit, description="OFFSET repeats and skips rows when one is added: page by the last key."))
        order = next(here(select, "orderby_clause"), None) if not unread(context) else None
        unique = {c.strip().upper() for c in self.unique_columns.split(",")}
        if order is not None:
            names = {bare(r.raw.split(".")[-1]) for r in parts(order, "column_reference")}
            if not any(n in unique or n.endswith("_ID") for n in names):
                found.append(LintResult(anchor=order, description="two rows can tie here: end the order with a unique column."))
        return found or None


class Rule_Relearn_RL07(BaseRule):
    """R:an-outer-join-is-undone-by-where, the count: count(*) is 1 for a parent with no children."""

    name = "relearn.count_star_outer"
    groups = ("all", "relearn")
    crawl_behaviour = SegmentSeekerCrawler({"select_statement"})

    def _eval(self, context: RuleContext) -> list[LintResult] | None:
        select = context.segment
        if not any(words(j).startswith("LEFT") for j in parts(select, "join_clause")):
            return None
        if next(here(select, "groupby_clause"), None) is None:
            return None
        clause = next(here(select, "select_clause"), None)
        calls = parts(clause, "function") if clause is not None else ()
        found = [LintResult(anchor=c, description="1 for a row with no match: count(right.id).") for c in calls if words(c) == "COUNT ( * )"]
        return found or None


class Rule_Relearn_RL08(BaseRule):
    """R:rows-are-locked-in-one-order. A shared lock that is raised later, or many rows locked in any order."""

    name = "relearn.lock_order"
    groups = ("all", "relearn")
    crawl_behaviour = SegmentSeekerCrawler({"select_statement"})

    def _eval(self, context: RuleContext) -> list[LintResult] | None:
        select = context.segment
        text = f" {words(select)} "
        if " FOR SHARE " in text or " FOR KEY SHARE " in text or " LOCK IN SHARE MODE " in text:
            return [LintResult(anchor=select, description="two sessions that both write next block each other: FOR UPDATE.")]
        if " FOR UPDATE " not in text and " FOR NO KEY UPDATE " not in text:
            return None
        if unread(context):
            return None
        where = next(here(select, "where_clause"), None)
        many = where is None or any(k in f" {words(where)} " for k in (" IN ", " ANY ", " < ", " > ", " <= ", " >= ", " BETWEEN "))
        if many and next(here(select, "orderby_clause"), None) is None:
            return [LintResult(anchor=select, description="many rows, locked in any order: ORDER BY the key.")]
        return None


class Rule_Relearn_RL09(BaseRule):
    """R:a-write-checks-how-many-rows-it-changed. A write with no WHERE changes them all."""

    name = "relearn.write_without_where"
    groups = ("all", "relearn")
    crawl_behaviour = SegmentSeekerCrawler({"update_statement", "delete_statement"})

    def _eval(self, context: RuleContext) -> list[LintResult] | None:
        if next(here(context.segment, "where_clause"), None) is None and not unread(context):
            return [LintResult(anchor=context.segment, description="this changes every row: say WHERE, or WHERE TRUE when you mean all.")]
        return None


class Rule_Relearn_RL10(BaseRule):
    """R:an-index-is-used-only-if-the-plan-says-so. A function on a column in WHERE hides it from its index."""

    name = "relearn.function_on_column"
    groups = ("all", "relearn")
    crawl_behaviour = SegmentSeekerCrawler({"where_clause"})
    config_keywords = ["wrapping_functions"]
    wrapping_functions: str

    def _eval(self, context: RuleContext) -> list[LintResult] | None:
        wrapping = tuple(f"{f.strip().upper()} (" for f in self.wrapping_functions.split(","))
        found = []
        for call in parts(context.segment, "function"):
            if words(call).startswith(wrapping) and next(parts(call, "column_reference"), None) is not None:
                found.append(LintResult(anchor=call, description="no plain index serves this: leave the column bare, or index the expression."))
        return found or None


class Rule_Relearn_RL11(BaseRule):
    """R:search-text-is-escaped-for-like. A bound text is still a pattern: its % and _ match anything."""

    name = "relearn.like_without_escape"
    groups = ("all", "relearn")
    crawl_behaviour = SegmentSeekerCrawler({"expression"})

    def _eval(self, context: RuleContext) -> list[LintResult] | None:
        code = [s for s in context.segment.raw_segments if s.is_code]
        for i, s in enumerate(code):
            if s.raw.upper() not in ("LIKE", "ILIKE"):
                continue
            rest = code[i + 1 :]
            ends = next((n for n, r in enumerate(rest) if r.raw.upper() in ("AND", "OR")), len(rest))
            pattern = rest[:ends]
            fixed = len(pattern) > 0 and all(r.raw.startswith("'") or r.raw in ("(", ")", "||") for r in pattern)
            if not fixed and "ESCAPE" not in [r.raw.upper() for r in pattern]:
                return [LintResult(anchor=s, description="this pattern is not fixed: escape the text and write ESCAPE, or use strpos.")]
        return None


class Rule_Relearn_RL12(BaseRule):
    """R:a-long-name-is-cut-without-an-error. PostgreSQL keeps 63 bytes of a name."""

    name = "relearn.long_name"
    groups = ("all", "relearn")
    crawl_behaviour = SegmentSeekerCrawler({"naked_identifier", "quoted_identifier"})

    def _eval(self, context: RuleContext) -> list[LintResult] | None:
        if len(context.segment.raw.strip('"').encode()) > 63:
            return [LintResult(anchor=context.segment, description="longer than 63 bytes: PostgreSQL cuts it, and two names may become one.")]
        return None
