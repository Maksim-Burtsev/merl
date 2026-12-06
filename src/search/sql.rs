use std::path::Path;

use regex::Regex;

use super::{Hit, SQL_NAME_PART, sql_create};

pub fn sql_cte(word: &str) -> String {
    let w = regex::escape(word);
    format!(
        r"(?i)^\s*(?:\)\s*)?(?:WITH\s+(?:RECURSIVE\s+)?|,\s*)?{w}(?:\s*\([^()]*\))?\s+AS(?:\s+(?:NOT\s+)?MATERIALIZED)?\s*\("
    )
}
pub fn sql_cte_sees(text: &str, cte: usize, word: &str, line: usize, col: usize) -> Option<bool> {
    let start = |l: usize| -> usize { text.split_inclusive('\n').take(l - 1).map(str::len).sum() };
    let head = Regex::new(&sql_cte(word)).expect("an escaped name keeps the pattern valid");
    let Some(m) = text.lines().nth(cte - 1).and_then(|l| head.find(l)) else {
        return Some(false);
    };
    let code = sql_code(text).0;
    let (from, end, ended) = sql_cte_reach(&code, start(cte) + m.end() - 1);
    let at = start(line) + col;
    if at <= from {
        Some(false)
    } else {
        ended.then_some(at <= end)
    }
}

fn sql_cte_reach(code: &str, open: usize) -> (usize, usize, bool) {
    let b = code.as_bytes();
    let (mut first, mut depth, mut close, mut i) = (0, None::<usize>, None, 0);
    let (mut ended, mut after) = (false, 0_usize);
    while i < b.len() {
        match b[i] {
            b'(' if close.is_some() => after += 1,
            b')' if close.is_some() => {
                if after == 0 {
                    ended = true;
                    break;
                }
                after -= 1;
            }
            b'(' if i >= open => depth = Some(depth.map_or(1, |d| d + 1)),
            b')' if close.is_none() => {
                depth = depth.map(|d| d - 1);
                if depth == Some(0) {
                    close = Some(i);
                }
            }
            b';' if i < open => first = i + 1,
            b';' => {
                ended = true;
                break;
            }
            _ => {}
        }
        i += 1;
    }
    let recursive = Regex::new(r"(?i)\bWITH\s+RECURSIVE\b").expect("a valid pattern");
    let from = if code.get(first..open).is_some_and(|t| recursive.is_match(t)) {
        open
    } else {
        close.unwrap_or(i)
    };
    (from, i, ended)
}

const SQL_IDENT: &str = r#"(?:"[^"]+"|`[^`]+`|[A-Za-z_]\w*)"#;

const SQL_SELECT_HEAD: &str = r"(?i)\bSELECT(?:\s+(?:(?:ALL|DISTINCTROW|HIGH_PRIORITY|STRAIGHT_JOIN|SQL_(?:SMALL_RESULT|BIG_RESULT|BUFFER_RESULT|NO_CACHE|CACHE|CALC_FOUND_ROWS))\b|DISTINCT\b(?:\s+ON\s*\([^()]*\))?))*(?:\s+TOP\s*(?:\([^()]*\)|\w+)(?:\s+PERCENT\b)?(?:\s+WITH\s+TIES\b)?)?";

pub fn sql_local(text: &str, at: usize, word: &str) -> (Vec<usize>, bool) {
    let (code, bodies) = sql_code(text);
    let line1 = |i: usize| text.bytes().take(i).filter(|&c| c == b'\n').count() + 1;
    match sql_aliases(&code, at, word) {
        None => (Vec::new(), false),
        Some(found) if !found.is_empty() => (found.into_iter().map(line1).collect(), false),
        Some(_) => match sql_variable(text, &code, &bodies, at, word) {
            (found, _) if found.is_empty() => (
                sql_named_here(&code, at, word)
                    .into_iter()
                    .map(line1)
                    .collect(),
                false,
            ),
            (found, column) => (found.into_iter().map(line1).collect(), column),
        },
    }
}

fn sql_variable(
    text: &str,
    code: &str,
    bodies: &[std::ops::Range<usize>],
    at: usize,
    word: &str,
) -> (Vec<usize>, bool) {
    let Some(body) = bodies.iter().find(|b| b.contains(&at)) else {
        return (Vec::new(), false);
    };
    let language = sql_language(text, code, body);
    let plpgsql = language == "plpgsql";
    let mut found: Vec<usize> = sql_parameter(code, body, word, plpgsql)
        .into_iter()
        .collect();
    if plpgsql {
        found.extend(sql_declared(code, body, at, word));
    }
    let Some((stmt, at)) = sql_statement(code, at) else {
        return (Vec::new(), false);
    };
    if found.is_empty() || sql_no_variable(stmt, at, word) {
        return (Vec::new(), false);
    }
    let use_column = plpgsql
        && sql_in_query(stmt, at, word)
        && Regex::new(r"(?i)#variable_conflict\s+use_column\b")
            .expect("a valid pattern")
            .is_match(code.get(body.clone()).unwrap_or_default());
    (found, language == "sql" || use_column)
}

fn sql_named_here(code: &str, at: usize, word: &str) -> Option<usize> {
    let (stmt, rel) = sql_statement(code, at)?;
    let r = sql_query_region(stmt, rel);
    let region = stmt.get(r.clone())?;
    let here = rel - r.start;
    let (before, after) = (region.get(..here)?, region.get(here + word.len()..)?);
    let branch = sql_branch(region, here);
    let found = sql_window_name(region, before, word)
        .or_else(|| sql_order_alias(region, before, after, word))
        .or_else(|| sql_list_column(region, here, word, branch.as_ref()?))
        .map(|n| r.start + n)
        .or_else(|| sql_cte_column(stmt, &r, rel, word, branch.as_ref()?))?;
    (found != rel).then_some(at - rel + found)
}

fn sql_branch(region: &str, here: usize) -> Option<std::ops::Range<usize>> {
    let select = Regex::new(r"(?i)\bSELECT\b").expect("a valid pattern");
    let stop =
        Regex::new(r"(?i)\b(?:UNION|INTERSECT|EXCEPT|RETURNING|ON\s+(?:CONFLICT|DUPLICATE))\b")
            .expect("a valid pattern");
    let from = select
        .find_iter(region.get(..here)?)
        .filter(|m| sql_top(region, m.start()))
        .last()?
        .start();
    let to = stop
        .find_iter(region.get(from..)?)
        .map(|m| from + m.start())
        .find(|&n| sql_top(region, n))
        .unwrap_or(region.len());
    (here < to).then_some(from..to)
}

fn sql_top(region: &str, i: usize) -> bool {
    region.get(..i).is_some_and(|t| sql_level(t) == 0)
}

fn sql_name(word: &str) -> String {
    let w = regex::escape(word);
    format!(r#"(?:"{w}"|\b{w}\b)"#)
}

fn sql_window_name(region: &str, before: &str, word: &str) -> Option<usize> {
    let over = Regex::new(r"(?i)\bOVER\s*(?:\(\s*)?$").expect("a valid pattern");
    if !over.is_match(before) {
        return None;
    }
    let window = Regex::new(r"(?i)\bWINDOW\s").expect("a valid pattern");
    let from = window
        .find_iter(region)
        .find(|m| sql_top(region, m.start()))?
        .start();
    let named = Regex::new(&format!(
        r"(?i)(?:\bWINDOW|,)\s*({})\s+AS\s*\(",
        sql_name(word)
    ))
    .expect("an escaped name keeps it valid");
    named
        .captures_iter(region.get(from..)?)
        .filter_map(|c| c.get(1))
        .map(|m| from + m.start())
        .find(|&n| sql_top(region, n))
}

fn sql_order_alias(region: &str, before: &str, after: &str, word: &str) -> Option<usize> {
    let order = Regex::new(r"(?i)\bORDER\s+BY\b").expect("a valid pattern");
    let ends = Regex::new(r"(?i)^\s*(?:$|[,;)]|(?:ASC|DESC|NULLS|LIMIT|OFFSET|FETCH|FOR)\b)")
        .expect("a valid pattern");
    let by = order
        .find_iter(before)
        .filter(|m| sql_top(region, m.start()))
        .last()?;
    let tail = before.get(by.end()..)?.trim_end();
    let bare = (tail.is_empty() || tail.ends_with(',')) && sql_depth(tail) == Some(0);
    if !bare || !sql_top(region, before.len()) || !ends.is_match(after) {
        return None;
    }
    sql_output_name(region, word)
}

fn sql_output_name(query: &str, word: &str) -> Option<usize> {
    let select = Regex::new(SQL_SELECT_HEAD).expect("a valid pattern");
    let clause = Regex::new(
        r"(?i)\b(?:FROM|INTO|WHERE|GROUP|HAVING|WINDOW|ORDER|LIMIT|OFFSET|FETCH|UNION|INTERSECT|EXCEPT)\b",
    )
    .expect("a valid pattern");
    let from = select
        .find_iter(query)
        .find(|m| sql_top(query, m.start()))?
        .end();
    let to = clause
        .find_iter(query.get(from..)?)
        .map(|m| from + m.start())
        .find(|&n| sql_top(query, n))
        .unwrap_or(query.len());
    let list = query.get(from..to)?;
    let alias = Regex::new(&format!(
        r#"(?i)(?:\bAS|([\w)'"]+))\s+({})\s*(?:,|$)"#,
        sql_name(word)
    ))
    .expect("an escaped name keeps it valid");
    alias
        .captures_iter(list)
        .filter(|c| {
            c.get(1)
                .is_none_or(|e| !SQL_EXPR_LEAD.contains(&e.as_str().to_ascii_lowercase().as_str()))
        })
        .filter_map(|c| c.get(2))
        .map(|m| from + m.start())
        .find(|&n| sql_top(query, n))
}

fn sql_list_column(
    region: &str,
    at: usize,
    word: &str,
    branch: &std::ops::Range<usize>,
) -> Option<usize> {
    let name = Regex::new(&format!(r"^(?:.*,)?\s*({})\s*(?:,|$)", sql_name(word)))
        .expect("an escaped name keeps it valid");
    sql_from_items(region)
        .into_iter()
        .filter(|(t, _)| sql_top(region, t.start) && branch.contains(&t.start))
        .find_map(|(_, a)| {
            let a = a?;
            let rest = region.get(a.end..)?;
            let open = a.end + rest.len() - rest.trim_start().strip_prefix('(')?.len();
            let close = open + region.get(open..)?.find(')')?;
            let list = region.get(open..close)?;
            let n = open + name.captures(list)?.get(1)?.start();
            (!(open..close).contains(&at)).then_some(n)
        })
}

fn sql_cte_column(
    stmt: &str,
    r: &std::ops::Range<usize>,
    at: usize,
    word: &str,
    branch: &std::ops::Range<usize>,
) -> Option<usize> {
    let region = stmt.get(r.clone())?;
    let name = Regex::new(&format!(r"^(?:.*,)?\s*({})\s*(?:,|$)", sql_name(word)))
        .expect("an escaped name keeps it valid");
    let mut found = sql_from_items(region)
        .into_iter()
        .filter(|(t, _)| sql_top(region, t.start) && branch.contains(&t.start))
        .filter_map(|(t, _)| {
            let table = region.get(t)?.trim_matches('"');
            let head = Regex::new(&format!(
                r"(?i)(?:\bWITH\s+(?:RECURSIVE\s+)?|,)\s*{}(?:\s*\(([^()]*)\))?\s+AS(?:\s+(?:NOT\s+)?MATERIALIZED)?\s*\(",
                sql_name(table)
            ))
            .ok()?;
            let seen = |c: &regex::Captures| c.get(0).is_some_and(|m| sql_cte_holds(stmt, m, at));
            let c = head.captures_iter(stmt).find(seen)?;
            let body = sql_query_region(stmt, c.get(0)?.end());
            if body.contains(&at) {
                return None;
            }
            if let Some(list) = c.get(1) {
                return Some(list.start() + name.captures(list.as_str())?.get(1)?.start());
            }
            Some(body.start + sql_output_name(stmt.get(body)?, word)?)
        });
    let first = found.next();
    found.next().is_none().then_some(first).flatten()
}

fn sql_statement(code: &str, at: usize) -> Option<(&str, usize)> {
    let s = code.get(..at)?.rfind(';').map_or(0, |n| n + 1);
    let e = code.get(at..)?.find(';').map_or(code.len(), |n| at + n);
    Some((code.get(s..e)?, at - s))
}

fn sql_no_variable(stmt: &str, at: usize, word: &str) -> bool {
    let (Some(before), Some(after)) = (stmt.get(..at), stmt.get(at + word.len()..)) else {
        return false;
    };
    let utility = Regex::new(
        r"(?is)(?:^|\b(?:BEGIN|THEN|ELSE|LOOP)\b)\s*(?:CREATE|ALTER|DROP|COMMENT|GRANT|REVOKE|TRUNCATE)\b",
    )
    .expect("a valid pattern");
    let named = Regex::new(r"(?is)\b(?:AS|CONSTRAINT)\s*$|\bON\s+CONFLICT\s*\([^()]*$")
        .expect("a valid pattern");
    let upsert = Regex::new(r"(?is)\bDO\s+UPDATE\s+SET\b").expect("a valid pattern");
    let lead = before.trim_end().to_ascii_lowercase();
    let upsert_target = upsert.is_match(before)
        && after.trim_start().starts_with('=')
        && (lead.ends_with(',') || lead.ends_with("set"));
    utility.is_match(before)
        || named.is_match(before)
        || upsert_target
        || sql_target_table(stmt, at, word).is_some()
}

fn sql_in_query(stmt: &str, at: usize, word: &str) -> bool {
    let insert = Regex::new(r"(?i)\b(?:INSERT|MERGE)\s+INTO\b").expect("a valid pattern");
    let plpgsql = Regex::new(r"(?i):=|\b(?:INTO|FOR|LOOP|THEN|ELSE)\b").expect("a valid pattern");
    let before = insert.replace_all(stmt.get(..at).unwrap_or_default(), "");
    let assigned = stmt
        .get(at + word.len()..)
        .is_some_and(|a| a.trim_start().starts_with(":="));
    !assigned && !plpgsql.is_match(&before)
}

fn sql_declared(code: &str, body: &std::ops::Range<usize>, at: usize, word: &str) -> Vec<usize> {
    let text = code.get(body.clone()).unwrap_or_default();
    let declare = Regex::new(r"(?i)\bDECLARE\b").expect("a valid pattern");
    let begin = Regex::new(r"(?i)\bBEGIN\b").expect("a valid pattern");
    let edge =
        Regex::new(r"(?i)\b(?:BEGIN|CASE|END(?:\s+(?:IF|LOOP|CASE))?)\b").expect("a valid pattern");
    let name = Regex::new(&format!(r"(?:^|;)\s*({SQL_IDENT})\s+\S")).expect("a valid pattern");
    let quoted = Regex::new(r#""[^"]*""#).expect("a valid pattern");
    let bare = quoted.replace_all(text, |c: &regex::Captures| " ".repeat(c[0].len()));
    let mut found = Vec::new();
    for d in declare.find_iter(&bare) {
        let Some(b) = begin.find_at(&bare, d.end()) else {
            continue;
        };
        let mut depth = 0_usize;
        let mut end = text.len();
        for m in edge.find_iter(bare.get(b.start()..).unwrap_or_default()) {
            let w = m.as_str().to_ascii_lowercase();
            if w == "begin" || w == "case" {
                depth += 1;
            } else if !w.ends_with("if") && !w.ends_with("loop") {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    end = b.start() + m.end();
                    break;
                }
            }
        }
        if !(d.start()..end).contains(&(at - body.start)) {
            continue;
        }
        let section = text.get(d.end()..b.start()).unwrap_or_default();
        found.extend(
            name.captures_iter(section)
                .filter_map(|c| c.get(1))
                .filter(|n| {
                    n.as_str()
                        .trim_matches(['"', '`'])
                        .eq_ignore_ascii_case(word)
                })
                .map(|n| body.start + d.end() + n.start()),
        );
    }
    found
}

fn sql_language(text: &str, code: &str, body: &std::ops::Range<usize>) -> String {
    let head_end = code
        .get(..body.start)
        .unwrap_or_default()
        .trim_end_matches(';')
        .len();
    let head_start = code
        .get(..head_end)
        .and_then(|h| h.rfind(';'))
        .map_or(0, |n| n + 1);
    let tag = Regex::new(r"^\$(?:[A-Za-z_]\w*)?\$").expect("a valid pattern");
    let tail_start = body.end
        + text
            .get(body.end..)
            .and_then(|t| tag.find(t))
            .map_or(0, |m| m.end());
    let tail_end = code
        .get(tail_start..)
        .and_then(|t| t.find(';'))
        .map_or(code.len(), |n| tail_start + n);
    let keyword = Regex::new(r"(?i)\bLANGUAGE\s+").expect("a valid pattern");
    let name = Regex::new(r"^'?(\w+)").expect("a valid pattern");
    let named = [head_start..head_end, tail_start..tail_end]
        .into_iter()
        .find_map(|r| {
            let m = keyword.find(code.get(r.clone())?)?;
            let c = name.captures(text.get(r.start + m.end()..)?)?;
            Some(c[1].to_ascii_lowercase())
        });
    let block = Regex::new(r"(?i)^\s*DO\b").expect("a valid pattern");
    named.unwrap_or_else(|| {
        if code
            .get(head_start..head_end)
            .is_some_and(|h| block.is_match(h))
        {
            "plpgsql".to_owned()
        } else {
            String::new()
        }
    })
}

pub(super) fn sql_string_end(b: &[u8], open: usize) -> Option<usize> {
    let escapes = open > 0
        && b[open - 1].eq_ignore_ascii_case(&b'e')
        && (open < 2 || !(b[open - 2].is_ascii_alphanumeric() || b[open - 2] == b'_'));
    let mut i = open + 1;
    while let Some(&c) = b.get(i) {
        match c {
            b'\\' if escapes => i += 2,
            b'\'' if b.get(i + 1) == Some(&b'\'') => i += 2,
            b'\'' => return Some(i + 1),
            _ => i += 1,
        }
    }
    None
}

pub(super) fn sql_nests(text: &str) -> bool {
    sql_lex(text, false).2
}

fn sql_comment_end(rest: &[u8], nests: bool) -> Option<usize> {
    let (mut depth, mut i) = (0_usize, 0);
    while i + 1 < rest.len() {
        match &rest[i..i + 2] {
            b"/*" if nests || depth == 0 => {
                depth += 1;
                i += 2;
            }
            b"*/" => {
                depth -= 1;
                i += 2;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => i += 1,
        }
    }
    None
}

fn sql_code(text: &str) -> (String, Vec<std::ops::Range<usize>>) {
    let (code, bodies, nests) = sql_lex(text, false);
    if nests {
        let (code, bodies, _) = sql_lex(text, true);
        (code, bodies)
    } else {
        (code, bodies)
    }
}

fn sql_lex(text: &str, nests: bool) -> (String, Vec<std::ops::Range<usize>>, bool) {
    let tag = Regex::new(r"^\$(?:[A-Za-z_]\w*)?\$").expect("a valid pattern");
    let (b, mut out) = (text.as_bytes(), text.as_bytes().to_vec());
    let (mut bodies, mut open, mut i) = (Vec::new(), None::<(usize, &str)>, 0);
    let mut stray = false;
    while i < b.len() {
        let rest = text.get(i..).unwrap_or_default();
        let skip = match b[i] {
            b'-' if rest.starts_with("--") => rest.find('\n'),
            b'/' if rest.starts_with("/*") => sql_comment_end(rest.as_bytes(), nests),
            b'*' if rest.starts_with("*/") => {
                stray = true;
                i += 1;
                continue;
            }
            b'\'' => sql_string_end(b, i).map(|end| end - i),
            b'"' => {
                i += rest
                    .get(1..)
                    .and_then(|r| r.find('"'))
                    .map_or(b.len(), |n| n + 2);
                continue;
            }
            b'$' if i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_') => {
                let Some(d) = tag.find(rest).map(|m| m.as_str()) else {
                    i += 1;
                    continue;
                };
                match open {
                    None => open = Some((i + d.len(), d)),
                    Some((from, t)) if t == d => {
                        bodies.push(from..i);
                        open = None;
                    }
                    Some(_) => {}
                }
                out[i..i + d.len()].fill(b';');
                i += d.len();
                continue;
            }
            _ => {
                i += 1;
                continue;
            }
        };
        let end = skip.map_or(b.len(), |n| (i + n).min(b.len()));
        out[i..end]
            .iter_mut()
            .filter(|c| **c != b'\n')
            .for_each(|c| *c = b' ');
        i = end;
    }
    (String::from_utf8_lossy(&out).into_owned(), bodies, stray)
}

fn sql_parameter(
    code: &str,
    body: &std::ops::Range<usize>,
    word: &str,
    outputs: bool,
) -> Option<usize> {
    let head_end = code.get(..body.start)?.trim_end_matches(';').len();
    let head_start = code.get(..head_end)?.rfind(';').map_or(0, |n| n + 1);
    let head = code.get(head_start..head_end)?;
    let create = Regex::new(&format!(
        r"(?i)\bCREATE\s+(?:OR\s+REPLACE\s+)?(?:FUNCTION|PROCEDURE)\s+{SQL_IDENT}(?:\s*\.\s*{SQL_IDENT})*\s*\("
    ))
    .expect("a valid pattern");
    let table = Regex::new(r"(?i)\bRETURNS\s+TABLE\s*\(").expect("a valid pattern");
    let params = create.find(head)?.end();
    let returned = table.find(head).filter(|_| outputs).map(|m| m.end());
    [Some(params), returned]
        .into_iter()
        .flatten()
        .find_map(|from| sql_list_name(head, from, word))
        .map(|n| head_start + n)
}

fn sql_list_name(head: &str, mut from: usize, word: &str) -> Option<usize> {
    let param = Regex::new(&format!(
        r"^\s*(?:(?i:IN|OUT|INOUT|VARIADIC)\s+)?({SQL_IDENT})\s+(\S+)"
    ))
    .expect("a valid pattern");
    let mut depth = 0_usize;
    for (i, c) in head.bytes().enumerate().skip(from) {
        if c == b'(' {
            depth += 1;
        } else if c == b')' && depth > 0 {
            depth -= 1;
        } else if (c == b',' || c == b')') && depth == 0 {
            let named = param.captures(head.get(from..i)?).filter(|p| {
                let (name, ty) = (&p[1], p[2].to_ascii_lowercase());
                !["in", "out", "inout", "variadic"].contains(&name.to_ascii_lowercase().as_str())
                    && !["precision", "varying", "with", "without"].contains(&ty.as_str())
                    && name.trim_matches(['"', '`']).eq_ignore_ascii_case(word)
            });
            if let Some(n) = named.and_then(|p| p.get(1)) {
                return Some(from + n.start());
            }
            if c == b')' {
                return None;
            }
            from = i + 1;
        }
    }
    None
}

const SQL_EXPR_LEAD: &[&str] = &[
    "select",
    "distinct",
    "all",
    "by",
    "and",
    "or",
    "not",
    "on",
    "where",
    "when",
    "then",
    "else",
    "in",
    "is",
    "case",
    "having",
    "returning",
    "set",
    "like",
    "ilike",
    "between",
    "as",
    "using",
    "values",
];

const SQL_NOT_ALIAS: &[&str] = &[
    "and",
    "or",
    "not",
    "is",
    "in",
    "on",
    "using",
    "where",
    "join",
    "inner",
    "left",
    "right",
    "full",
    "outer",
    "cross",
    "natural",
    "lateral",
    "group",
    "order",
    "having",
    "limit",
    "offset",
    "fetch",
    "for",
    "window",
    "union",
    "except",
    "intersect",
    "minus",
    "returning",
    "set",
    "values",
    "select",
    "from",
    "with",
    "as",
    "into",
    "tablesample",
    "when",
    "then",
    "else",
    "end",
    "only",
    "straight_join",
    "use",
    "force",
    "ignore",
    "partition",
    "qualify",
    "connect",
    "start",
    "pivot",
    "unpivot",
    "go",
    "apply",
    "between",
    "like",
];

type SqlFromItem = (std::ops::Range<usize>, Option<std::ops::Range<usize>>);

fn sql_aliases(code: &str, at: usize, word: &str) -> Option<Vec<usize>> {
    let s = code.get(..at)?.rfind(';').map_or(0, |n| n + 1);
    let e = code.get(at..)?.find(';').map_or(code.len(), |n| at + n);
    let stmt = code.get(s..e)?;
    let mut found = Vec::new();
    for (table, alias) in sql_from_items(stmt) {
        let on = |r: &std::ops::Range<usize>| r.contains(&(at - s));
        if on(&table) || alias.as_ref().is_some_and(on) {
            return None;
        }
        let named = |r: &std::ops::Range<usize>| {
            stmt.get(r.clone())
                .is_some_and(|t| t.trim_matches(['"', '`']).eq_ignore_ascii_case(word))
        };
        found.extend(
            alias
                .filter(named)
                .and_then(|a| sql_scope_seen(stmt, a.start, at - s).map(|g| (g, s + a.start))),
        );
    }
    let inner = found.iter().map(|&(g, _)| g).max();
    Some(
        found
            .into_iter()
            .filter(|&(g, _)| Some(g) == inner)
            .map(|(_, a)| a)
            .collect(),
    )
}

fn sql_scope_seen(stmt: &str, alias: usize, at: usize) -> Option<usize> {
    let set = Regex::new(r"(?i)\b(?:UNION|EXCEPT|INTERSECT)\b").expect("a valid pattern");
    let std::ops::Range {
        start: from,
        end: close,
    } = sql_query_region(stmt, alias);
    if !(from..close).contains(&at) {
        return None;
    }
    let region = stmt.get(from..close)?;
    let (lo, hi) = (alias.min(at) - from, alias.max(at) - from);
    let split = set.find_iter(region).any(|m| {
        (lo..hi).contains(&m.start()) && region.get(..m.start()).is_some_and(|t| sql_level(t) == 0)
    });
    (!split).then_some(from)
}

fn sql_from_items(stmt: &str) -> Vec<SqlFromItem> {
    let start = Regex::new(r"(?i)\b(?:FROM|JOIN)\s").expect("a valid pattern");
    let name = Regex::new(&format!(
        r"^\s*(?:(?i:ONLY)\s+)?({SQL_IDENT}(?:\s*\.\s*{SQL_IDENT})*)"
    ))
    .expect("a valid pattern");
    let alias = Regex::new(&format!(r"^(?:\s+(?i:AS))?\s+({SQL_IDENT})")).expect("a valid pattern");
    let keyword = |r: &std::ops::Range<usize>| {
        stmt.get(r.clone())
            .is_some_and(|t| SQL_NOT_ALIAS.contains(&t.to_ascii_lowercase().as_str()))
    };
    let mut items = Vec::new();
    for m in start.find_iter(stmt) {
        let mut i = m.end();
        while let Some(n) = stmt
            .get(i..)
            .and_then(|r| name.captures(r))
            .and_then(|c| c.get(1))
        {
            let table = i + n.start()..i + n.end();
            if keyword(&table) {
                break;
            }
            i = table.end;
            let named = stmt
                .get(i..)
                .and_then(|r| alias.captures(r))
                .and_then(|c| c.get(1));
            let aliased = named.map(|a| i + a.start()..i + a.end()).filter(|a| {
                !keyword(a)
                    && !stmt
                        .get(a.end..)
                        .is_some_and(|r| r.trim_start().starts_with('.'))
            });
            if let Some(a) = &aliased {
                i = a.end;
            }
            items.push((table, aliased));
            match stmt.get(i..).and_then(|r| r.trim_start().strip_prefix(',')) {
                Some(r) => i = stmt.len() - r.len(),
                None => break,
            }
        }
    }
    items
}

pub fn sql_same_schema(lead: &str, decl: &str) -> Option<bool> {
    let unquote = |s: &str| s.trim_matches(['"', '`']).to_ascii_lowercase();
    let used = Regex::new(&format!(r"({SQL_NAME_PART})\s*\.\s*$")).expect("a valid pattern");
    let declared =
        Regex::new(&format!(r"{}({SQL_NAME_PART})\s*\.", sql_create!())).expect("a valid pattern");
    let used = unquote(&used.captures(lead)?[1]);
    Some(
        declared
            .captures(decl)
            .is_some_and(|c| unquote(&c[1]) == used),
    )
}

pub fn sql_defines_quoted(decl: &str, word: &str) -> bool {
    let name = format!(r"(?:{SQL_NAME_PART}\.)?({SQL_NAME_PART})");
    let head = format!(r"(?:{}{name})|(?i:\sRENAME\s+TO\s+{name})", sql_create!());
    let Some(c) = Regex::new(&head).expect("a valid pattern").captures(decl) else {
        return true;
    };
    let spelled = c.get(1).or_else(|| c.get(2)).map_or("", |m| m.as_str());
    let bare = spelled.trim_matches(['"', '`']);
    if bare.len() < spelled.len() {
        bare == word
    } else {
        bare.to_ascii_lowercase() == word
    }
}

pub fn sql_renames(line: &str) -> bool {
    Regex::new(r"(?i)^\s*ALTER\s.*\sRENAME\s+TO\s")
        .expect("a valid pattern")
        .is_match(line)
}

fn sql_migration(path: &Path) -> Option<(&Path, &str, bool)> {
    let down = match path.file_name()?.to_str()? {
        "up.sql" => false,
        "down.sql" => true,
        _ => return None,
    };
    let folder = path.parent()?;
    Some((folder.parent()?, folder.file_name()?.to_str()?, down))
}

fn sql_runs_before(a: &str, b: &str) -> Option<bool> {
    let version = |f: &str| -> Option<String> {
        let v: String = f.split('_').next()?.chars().filter(|&c| c != '-').collect();
        (!v.is_empty() && v.bytes().all(|c| c.is_ascii_digit())).then_some(v)
    };
    let (x, y) = (version(a)?, version(b)?);
    if x.starts_with(&y) || y.starts_with(&x) {
        return None;
    }
    let numeric = |v: &str| {
        let t = v.trim_start_matches('0');
        (t.len(), t.to_owned())
    };
    let before = x < y;
    (before == (numeric(&x) < numeric(&y))).then_some(before)
}

fn sql_identity(text: &str) -> Option<String> {
    static OBJECT: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| {
        Regex::new(&format!(
            r"(?i)\b(TABLE|VIEW|INDEX|FUNCTION|PROCEDURE|TRIGGER|TYPE|SCHEMA|SEQUENCE|DOMAIN|EXTENSION|DATABASE|ROLE|USER|ENUM)\s+(?:IF\s+(?:NOT\s+)?EXISTS\s+)?(?:(?:ONLY|CONCURRENTLY)\s+)?({SQL_IDENT}(?:\s*\.\s*{SQL_IDENT})*)"
        ))
        .expect("a valid pattern")
    });
    static ON: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| {
        Regex::new(&format!(
            r"(?i)\sON\s+({SQL_IDENT}(?:\s*\.\s*{SQL_IDENT})*)"
        ))
        .expect("a valid pattern")
    });
    let norm = |t: &str| {
        t.chars()
            .filter(|c| !c.is_whitespace() && !matches!(c, '"' | '`'))
            .collect::<String>()
            .to_ascii_lowercase()
    };
    let c = OBJECT.captures(text)?;
    let (kind, named) = (c[1].to_ascii_lowercase(), c.get(2)?);
    let qualified = norm(named.as_str());
    let schema = qualified.rsplit_once('.').map_or("", |s| s.0);
    let rest = text.get(named.end()..)?;
    let of = match kind.as_str() {
        "trigger" => norm(&ON.captures(rest)?[1]),
        "function" | "procedure" => {
            let args = rest.trim_start().strip_prefix('(')?;
            let mut depth = 0_usize;
            let end = args.char_indices().find_map(|(i, c)| match c {
                '(' => {
                    depth += 1;
                    None
                }
                ')' if depth == 0 => Some(i),
                ')' => {
                    depth -= 1;
                    None
                }
                _ => None,
            })?;
            norm(args.get(..end)?)
        }
        _ => String::new(),
    };
    Some(format!("{kind} {schema} {of}"))
}

pub fn sql_in_effect(here: &Path, line1: usize, hits: &[Hit]) -> Option<Vec<usize>> {
    let (dir, cursor, down) = sql_migration(here)?;
    let mut best: Vec<(String, usize, &str, bool)> = Vec::new();
    for (i, h) in hits.iter().enumerate() {
        let Some((_, folder, h_down)) = sql_migration(&h.path).filter(|m| m.0 == dir) else {
            continue;
        };
        let earlier = if folder == cursor {
            if h.path == here {
                h.line1 < line1
            } else {
                down && !h_down
            }
        } else {
            !h_down && sql_runs_before(folder, cursor)?
        };
        if !earlier {
            continue;
        }
        let kind = sql_identity(&h.text)?;
        match best.iter_mut().find(|b| b.0 == kind) {
            None => best.push((kind, i, folder, h_down)),
            Some(b) => {
                let later = if b.2 == folder {
                    (h_down, h.line1) > (b.3, hits[b.1].line1)
                } else {
                    sql_runs_before(b.2, folder)?
                };
                if later {
                    *b = (kind, i, folder, h_down);
                }
            }
        }
    }
    Some(best.into_iter().map(|b| b.1).collect())
}

pub fn sql_alias_table(text: &str, at: usize, qualifier: &str) -> Option<String> {
    let (code, _) = sql_code(text);
    let s = code.get(..at)?.rfind(';').map_or(0, |n| n + 1);
    let e = code.get(at..)?.find(';').map_or(code.len(), |n| at + n);
    let stmt = code.get(s..e)?;
    let unquote = |t: &str| t.trim().trim_matches(['"', '`']).to_ascii_lowercase();
    let q = unquote(qualifier);
    let comment = Regex::new(&format!(
        r"(?i)^\s*COMMENT\s+ON\s+COLUMN\s+{SQL_IDENT}\s*\.\s*$"
    ))
    .expect("a valid pattern");
    if comment.is_match(code.get(s..at)?) {
        return Some(q);
    }
    if q == "excluded" {
        return sql_insert_target(stmt, at - s);
    }
    let last = |t: &str| t.rsplit('.').next().unwrap_or(t).to_owned();
    let alias = |a: Option<&str>| a.map(unquote);
    let mut items: Vec<(String, Option<String>)> = sql_from_items(stmt)
        .into_iter()
        .filter_map(|(t, a)| {
            Some((
                sql_qualified(stmt.get(t)?),
                alias(a.and_then(|a| stmt.get(a))),
            ))
        })
        .collect();
    let mut inner = Vec::new();
    for c in sql_update().captures_iter(stmt) {
        let item = (sql_qualified(&c[1]), alias(c.get(2).map(|a| a.as_str())));
        match stmt.get(c.get(0)?.start()..at - s).and_then(sql_depth) {
            Some(0) => items.push(item),
            Some(_) => inner.push(item),
            None => {}
        }
    }
    let pick = |items: &[(String, Option<String>)]| {
        let aliased: Vec<String> = items
            .iter()
            .filter(|(_, a)| a.as_ref() == Some(&q))
            .map(|(t, _)| t.clone())
            .collect();
        if aliased.is_empty() {
            items
                .iter()
                .filter(|(t, a)| a.is_none() && last(t) == q)
                .map(|(t, _)| t.clone())
                .collect()
        } else {
            aliased
        }
    };
    let mut tables = pick(&items);
    if tables.is_empty() {
        tables = pick(&inner);
    }
    tables.sort();
    tables.dedup();
    let cte = Regex::new(&sql_cte(&last(tables.first()?))).expect("an escaped name keeps it valid");
    match tables.as_slice() {
        [t] if !stmt.lines().any(|l| cte.is_match(l)) => Some(t.clone()),
        _ => None,
    }
}

pub const SQL_TRIGGER: &str = r"(?i)^\s*CREATE\s+(?:OR\s+REPLACE\s+)?(?:CONSTRAINT\s+)?TRIGGER\b";

pub fn sql_trigger_function(text: &str, at: usize, qualifier: &str) -> Option<String> {
    let q = qualifier.to_ascii_lowercase();
    if q != "new" && q != "old" {
        return None;
    }
    let (code, bodies) = sql_code(text);
    let (stmt, _) = sql_statement(&code, at)?;
    let named = Regex::new(&format!(r"(?i)\b{q}\b\s*(.?)")).expect("a valid pattern");
    if named.captures_iter(stmt).any(|c| &c[1] != ".") {
        return None;
    }
    let body = bodies.iter().find(|b| b.contains(&at))?;
    let head_end = code.get(..body.start)?.trim_end_matches(';').len();
    let head_start = code.get(..head_end)?.rfind(';').map_or(0, |n| n + 1);
    let create = Regex::new(&format!(
        r"(?i)^\s*CREATE\s+(?:OR\s+REPLACE\s+)?FUNCTION\s+({SQL_IDENT}(?:\s*\.\s*{SQL_IDENT})*)\s*\("
    ))
    .expect("a valid pattern");
    Some(sql_qualified(
        &create.captures(code.get(head_start..head_end)?)?[1],
    ))
}

pub fn sql_trigger_on(text: &str, line1: usize, function: &str) -> Option<String> {
    static TRIGGER: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| {
        let name = format!(r"{SQL_IDENT}(?:\s*\.\s*{SQL_IDENT})*");
        Regex::new(&format!(
            r"(?is)^\s*CREATE\s+(?:OR\s+REPLACE\s+)?(?:CONSTRAINT\s+)?TRIGGER\s+{SQL_IDENT}\s.*?\sON\s+({name})\s.*?\bEXECUTE\s+(?:FUNCTION|PROCEDURE)\s+({name})\s*\("
        ))
        .expect("a valid pattern")
    });
    let (code, _) = sql_code(text);
    let start: usize = code
        .split_inclusive('\n')
        .take(line1.saturating_sub(1))
        .map(str::len)
        .sum();
    let rest = code.get(start..)?;
    let c = TRIGGER.captures(rest.get(..rest.find(';').unwrap_or(rest.len()))?)?;
    let runs = sql_qualified(&c[2]);
    let same = runs == function
        || (!runs.contains('.') && function.rsplit_once('.').is_some_and(|(_, f)| f == runs));
    same.then(|| sql_qualified(&c[1]))
}

fn sql_name_pattern(table: &str) -> String {
    table
        .split('.')
        .map(|n| {
            let n = regex::escape(n);
            format!(r#"(?:"{n}"|{n}\b)"#)
        })
        .collect::<Vec<_>>()
        .join(r"\s*\.\s*")
}

fn sql_alter_head(table: &str) -> String {
    let table = sql_name_pattern(table);
    format!(r"(?i)^\s*ALTER\s+TABLE\s+(?:IF\s+EXISTS\s+)?(?:ONLY\s+)?{table}")
}

pub fn sql_column_pattern(table: &str, column: &str) -> String {
    let alter = sql_alter_head(table);
    let table = sql_name_pattern(table);
    let column = sql_name_pattern(column);
    let add = format!(r"ADD\s+(?:COLUMN\s+)?(?:IF\s+NOT\s+EXISTS\s+)?{column}");
    let rename = format!(r"RENAME\s+(?:COLUMN\s+)?\S+\s+TO\s+{column}");
    format!(
        r"(?i)^\s*CREATE\s+(?:(?:TEMP|TEMPORARY|UNLOGGED)\s+)*TABLE\s+(?:IF\s+NOT\s+EXISTS\s+)?{table}(?:\s*\(|\s*$|\s+AS\b)|{alter}.*\s{add}|{alter}\s+{rename}|^\s*(?:{add}|{rename})"
    )
}

pub fn sql_renamed_to(table: &str) -> String {
    let last = sql_name_pattern(table.rsplit('.').next().unwrap_or(table));
    format!(
        r"(?i)^\s*ALTER\s+TABLE\s+(?:IF\s+EXISTS\s+)?(?:ONLY\s+)?({SQL_IDENT}(?:\s*\.\s*{SQL_IDENT})*)\s+RENAME\s+TO\s+{last}\s*(?:;|$)"
    )
}

pub fn sql_renamed_from(line: &str, table: &str) -> Option<String> {
    let old = sql_qualified(
        Regex::new(&sql_renamed_to(table))
            .expect("an escaped name keeps it valid")
            .captures(line)?
            .get(1)?
            .as_str(),
    );
    match (table.rsplit_once('.'), old.rsplit_once('.')) {
        (Some((a, _)), Some((b, _))) if a != b => None,
        _ => Some(old),
    }
}

pub fn sql_alters(text: &str, line1: usize, table: &str) -> bool {
    let (code, _) = sql_code(text);
    let at: usize = code
        .split_inclusive('\n')
        .take(line1 - 1)
        .map(str::len)
        .sum();
    let head = code.get(..at).unwrap_or_default();
    let s = head.rfind(';').map_or(0, |n| n + 1);
    Regex::new(&sql_alter_head(table))
        .expect("an escaped name keeps it valid")
        .is_match(head.get(s..).unwrap_or_default())
}

fn sql_query_region(stmt: &str, at: usize) -> std::ops::Range<usize> {
    let query = Regex::new(r"(?i)^\s*(?:SELECT|WITH|VALUES)\b").expect("a valid pattern");
    let b = stmt.as_bytes();
    let (mut depth, mut from) = (0_usize, 0);
    for i in (0..at.min(b.len())).rev() {
        match b[i] {
            b')' => depth += 1,
            b'(' if depth > 0 => depth -= 1,
            b'(' if stmt.get(i + 1..).is_some_and(|r| query.is_match(r)) => {
                from = i + 1;
                break;
            }
            _ => {}
        }
    }
    let mut to = b.len();
    depth = 0;
    for (i, &c) in b.iter().enumerate().skip(from) {
        match c {
            b'(' => depth += 1,
            b')' if depth == 0 => {
                to = i;
                break;
            }
            b')' => depth -= 1,
            _ => {}
        }
    }
    from..to
}

fn sql_depth(t: &str) -> Option<isize> {
    t.bytes().try_fold(0_isize, |d, b| {
        let d = d + isize::from(b == b'(') - isize::from(b == b')');
        (d >= 0).then_some(d)
    })
}

fn sql_level(t: &str) -> isize {
    t.bytes().fold(0, |d, c| match c {
        b'(' => d + 1,
        b')' => d - 1,
        _ => d,
    })
}

pub fn sql_bare_table(text: &str, at: usize, word: &str) -> Option<String> {
    let (code, _) = sql_code(text);
    let s = code.get(..at)?.rfind(';').map_or(0, |n| n + 1);
    let e = code.get(at..)?.find(';').map_or(code.len(), |n| at + n);
    let (stmt, at) = (code.get(s..e)?, at - s);
    let (before, after) = (stmt.get(..at)?, stmt.get(at + word.len()..)?);
    let into = Regex::new(r"(?i)\bINTO\s*$").expect("a valid pattern");
    let typed = Regex::new(&format!(
        r"(?is)(?:::|\bTYPE\s|\bADD(?:\s+COLUMN)?(?:\s+IF\s+NOT\s+EXISTS)?\s+{SQL_IDENT}\s)\s*$"
    ))
    .expect("a valid pattern");
    if after.trim_start().starts_with('.') {
        let w = sql_qualified(word);
        let target = sql_update()
            .captures_iter(stmt)
            .chain(sql_merge().captures_iter(stmt))
            .any(|c| {
                let t = sql_qualified(&c[1]);
                t.rsplit('.').next() == Some(w.as_str())
                    || c.get(2).is_some_and(|a| sql_qualified(a.as_str()) == w)
            });
        return if target {
            None
        } else {
            sql_target_table(stmt, at, word)
        };
    }
    if after.trim_start().starts_with('(') || into.is_match(before) || typed.is_match(before) {
        return None;
    }
    let name = format!(r"{SQL_IDENT}(?:\s*\.\s*{SQL_IDENT})*");
    let table = sql_qualified;
    let alter = Regex::new(&format!(
        r"(?i)^\s*ALTER\s+TABLE\s+(?:IF\s+EXISTS\s+)?(?:ONLY\s+)?({name})\s"
    ))
    .expect("a valid pattern");
    if let Some(c) = alter.captures(stmt) {
        let declares =
            Regex::new(r"(?i)\b(?:ADD(?:\s+COLUMN)?(?:\s+IF\s+NOT\s+EXISTS)?|TO|CONSTRAINT)\s+$")
                .expect("a valid pattern");
        let refers = Regex::new(r"(?i)\bREFERENCES\b").expect("a valid pattern");
        let column = at > c.get(1)?.end() && !declares.is_match(before) && !refers.is_match(stmt);
        return column.then(|| table(&c[1]));
    }
    let trigger = Regex::new(&format!(
        r"(?is)^\s*CREATE\s+(?:OR\s+REPLACE\s+)?(?:CONSTRAINT\s+)?TRIGGER\s.*?\bUPDATE\s+OF\s+(.*?)\s+ON\s+({name})"
    ))
    .expect("a valid pattern");
    if let Some(c) = trigger.captures(stmt) {
        return c.get(1)?.range().contains(&at).then(|| table(&c[2]));
    }
    let index = Regex::new(&format!(
        r"(?is)^\s*CREATE\s+(?:UNIQUE\s+)?INDEX\b.*?\bON\s+(?:ONLY\s+)?({name})(?:\s+USING\s+\w+)?\s*\("
    ))
    .expect("a valid pattern");
    if let Some(c) = index.captures(stmt) {
        let open = c.get(0)?.end();
        let inside = at >= open && sql_depth(stmt.get(open..at)?).is_some();
        return inside.then(|| table(&c[1]));
    }
    let output = Regex::new(r"(?i)\b(?:AS|CONSTRAINT)\s*$").expect("a valid pattern");
    if let Some(t) = sql_insert_target(stmt, at).filter(|_| !output.is_match(before)) {
        return Some(t);
    }
    sql_target_table(stmt, at, word).or_else(|| sql_scope_table(stmt, at, word, &sql_update()))
}

fn sql_update() -> Regex {
    Regex::new(&format!(
        r"(?i)\bUPDATE\s+(?:ONLY\s+)?({SQL_IDENT}(?:\s*\.\s*{SQL_IDENT})*)(?:\s+(?:AS\s+)?({SQL_IDENT}))?\s+SET\s"
    ))
    .expect("a valid pattern")
}

fn sql_merge() -> Regex {
    Regex::new(&format!(
        r"(?i)\bMERGE\s+INTO\s+(?:ONLY\s+)?({SQL_IDENT}(?:\s*\.\s*{SQL_IDENT})*)(?:\s+(?:AS\s+)?({SQL_IDENT}))?"
    ))
    .expect("a valid pattern")
}

fn sql_target_table(stmt: &str, at: usize, word: &str) -> Option<String> {
    let (before, after) = (stmt.get(..at)?, stmt.get(at + word.len()..)?);
    let insert = Regex::new(&format!(
        r"(?i)\bINSERT\s+INTO\s+({SQL_IDENT}(?:\s*\.\s*{SQL_IDENT})*)(?:\s+AS\s+{SQL_IDENT})?\s*\(([^()]*)\)"
    ))
    .expect("a valid pattern");
    let query = Regex::new(r"(?i)^\s*(?:SELECT|WITH|VALUES)\b").expect("a valid pattern");
    if let Some(c) = insert.captures_iter(stmt).find(|c| {
        c.get(2)
            .is_some_and(|l| l.range().contains(&at) && !query.is_match(l.as_str()))
    }) {
        return Some(sql_qualified(&c[1]));
    }
    let merge = sql_merge();
    let clause =
        Regex::new(r"(?i)\bINSERT\s*\(([^()]*)\)|\bUPDATE\s+SET\s").expect("a valid pattern");
    if let Some(m) = merge.captures(stmt) {
        let from = m.get(0)?.end();
        let hit = clause
            .captures_iter(stmt.get(from..)?)
            .any(|c| match c.get(1) {
                Some(l) => (from + l.start()..from + l.end()).contains(&at),
                None => c
                    .get(0)
                    .and_then(|s| before.get(from + s.end()..))
                    .is_some_and(|set| sql_set_target(set, after)),
            });
        return hit.then(|| sql_qualified(&m[1]));
    }
    sql_update().captures_iter(stmt).find_map(|c| {
        let set = before.get(c.get(0)?.end()..)?;
        sql_set_target(set, after).then(|| sql_qualified(&c[1]))
    })
}

fn sql_set_target(set: &str, after: &str) -> bool {
    let suffix = Regex::new(&format!(r"^(?:\s*\[[^\[\]]*\]|\s*\.\s*{SQL_IDENT})*\s*"))
        .expect("a valid pattern");
    let set_ends = Regex::new(r"(?i)\b(?:FROM|WHERE|RETURNING)\b|\bWHEN\s+(?:NOT\s+)?MATCHED\b")
        .expect("a valid pattern");
    let after = after
        .get(suffix.find(after).map_or(0, |m| m.end())..)
        .unwrap_or_default();
    let listed = set.rfind('(').and_then(|open| {
        let close = after.find(')')?;
        let inside = set.get(open..)?.contains(')') || after.get(..close)?.contains('(');
        (sql_level(set) == 1 && after.starts_with([',', ')']) && !inside)
            .then(|| (set.get(..open), after.get(close + 1..)))
    });
    let (Some(lead), Some(tail)) = listed.unwrap_or((Some(set), Some(after))) else {
        return false;
    };
    let lead = lead.trim_end();
    sql_level(lead) == 0
        && !set_ends.is_match(set)
        && tail.trim_start().starts_with('=')
        && (lead.is_empty() || lead.ends_with(','))
}

fn sql_insert_target(stmt: &str, at: usize) -> Option<String> {
    let head = Regex::new(&format!(
        r"(?i)\bINSERT\s+INTO\s+({SQL_IDENT}(?:\s*\.\s*{SQL_IDENT})*)"
    ))
    .expect("a valid pattern");
    let tail = Regex::new(r"(?i)\bON\s+CONFLICT\b|\bRETURNING\b").expect("a valid pattern");
    let c = head.captures(stmt)?;
    let from = c.get(0)?.end();
    let owned = tail
        .find_iter(stmt.get(..at)?)
        .any(|m| m.start() >= from && stmt.get(..m.start()).is_some_and(|t| sql_level(t) == 0));
    (owned && sql_query_region(stmt, at).start == 0).then(|| sql_qualified(&c[1]))
}

fn sql_qualified(t: &str) -> String {
    let parts: Vec<String> = t
        .split('.')
        .map(|p| p.trim().trim_matches(['"', '`']).to_ascii_lowercase())
        .collect();
    parts.join(".")
}

fn sql_scope_table(stmt: &str, whole_at: usize, word: &str, update: &Regex) -> Option<String> {
    let table = sql_qualified;
    let r = sql_query_region(stmt, whole_at);
    let (region, at) = (stmt.get(r.clone())?, whole_at - r.start);
    let hidden =
        Regex::new(r"(?i)\bUSING\b|\bLATERAL\b|\b(?:FROM|JOIN)\s*\(").expect("a valid pattern");
    let named = Regex::new(&format!(
        r#"(?i)\bAS\s+(?:"{w}"|{w}\b)"#,
        w = regex::escape(word)
    ))
    .expect("an escaped name keeps it valid");
    let unnamed = Regex::new(&format!(
        r#"(?i)([\w)'"]+)\s+(?:"{w}"|{w}\b)\s*(?:,|\bFROM\b)"#,
        w = regex::escape(word)
    ))
    .expect("an escaped name keeps it valid");
    let alias = |c: regex::Captures| !SQL_EXPR_LEAD.contains(&c[1].to_ascii_lowercase().as_str());
    let bare = Regex::new(SQL_SELECT_HEAD)
        .expect("a valid pattern")
        .replace_all(region, "SELECT");
    let body =
        Regex::new(r"(?i)\bAS(?:\s+(?:NOT\s+)?MATERIALIZED)?\s*\($").expect("a valid pattern");
    let output = |m: regex::Match| {
        let q = sql_query_region(region, m.start()).start;
        let in_cte = q > 0 && region.get(..q).is_some_and(|t| body.is_match(t));
        let own = region
            .get(at + word.len()..m.start())
            .is_some_and(|g| g.trim().is_empty());
        !in_cte && !own
    };
    if hidden.is_match(region)
        || named.find_iter(region).any(output)
        || unnamed.captures_iter(&bare).any(alias)
    {
        return None;
    }
    let top = |i: usize| region.get(..i).is_some_and(|t| sql_level(t) == 0);
    let order = Regex::new(r"(?i)\bORDER\s+BY\b").expect("a valid pattern");
    let scope = sql_branch(region, at)
        .filter(|b| {
            !order
                .find_iter(region.get(b.start..at).unwrap_or_default())
                .any(|m| top(b.start + m.start()))
        })
        .unwrap_or(0..region.len());
    let read = |i: usize| top(i) && scope.contains(&i);
    let mut tables = Vec::new();
    for (t, a) in sql_from_items(region)
        .into_iter()
        .filter(|(t, _)| read(t.start))
    {
        if t.contains(&at) || a.as_ref().is_some_and(|a| a.contains(&at)) {
            return None;
        }
        let rest = region
            .get(a.as_ref().map_or(t.end, |a| a.end)..)?
            .trim_start();
        let next = rest.strip_prefix(',').map(str::trim_start);
        if rest.starts_with('(') || next.is_some_and(|n| n.starts_with('(')) {
            return None;
        }
        tables.push(table(region.get(t)?));
    }
    tables.extend(
        update
            .captures_iter(region)
            .filter(|c| c.get(0).is_some_and(|m| read(m.start())))
            .map(|c| table(&c[1])),
    );
    tables.sort();
    tables.dedup();
    let [t] = tables.as_slice() else {
        return None;
    };
    let last = regex::escape(t.rsplit('.').next().unwrap_or(t));
    let cte = Regex::new(&format!(
        r"(?i)\b{last}(?:\s*\([^()]*\))?\s+AS(?:\s+(?:NOT\s+)?MATERIALIZED)?\s*\("
    ))
    .expect("an escaped name keeps it valid");
    (!cte
        .find_iter(stmt)
        .any(|m| sql_cte_holds(stmt, m, whole_at)))
    .then(|| t.clone())
}

fn sql_cte_holds(stmt: &str, head: regex::Match, at: usize) -> bool {
    let open = head.end() - 1;
    let (from, end, _) = sql_cte_reach(stmt, open);
    let name = Regex::new(&format!(
        r"(?i)^(?:,|\bWITH\s+(?:RECURSIVE\s+)?)?\s*({SQL_IDENT})"
    ))
    .expect("a valid pattern");
    let reads_itself = name.captures(head.as_str()).is_some_and(|c| {
        let name = regex::escape(c[1].trim_matches(['"', '`']));
        Regex::new(&format!(r"(?is)\bUNION\b.*\b{name}\b"))
            .is_ok_and(|r| stmt.get(open..from).is_some_and(|body| r.is_match(body)))
    });
    (from == open || from < at || reads_itself)
        && at <= end
        && sql_query_region(stmt, head.start()).contains(&at)
}

pub fn sql_parents(text: &str, create: usize) -> Vec<String> {
    let (code, _) = sql_code(text);
    let from: usize = code
        .split_inclusive('\n')
        .take(create - 1)
        .map(str::len)
        .sum();
    let rest = code.get(from..).unwrap_or_default();
    let stmt = rest
        .get(..rest.find(';').unwrap_or(rest.len()))
        .unwrap_or_default();
    let name = format!(r"{SQL_IDENT}(?:\s*\.\s*{SQL_IDENT})*");
    let like = Regex::new(&format!(r"(?i)[(,]\s*LIKE\s+({name})")).expect("a valid pattern");
    let inherits = Regex::new(r"(?i)\)\s*INHERITS\s*\(([^()]*)\)").expect("a valid pattern");
    let mut parents: Vec<String> = like
        .captures_iter(stmt)
        .map(|c| sql_qualified(&c[1]))
        .collect();
    parents.extend(
        inherits
            .captures_iter(stmt)
            .flat_map(|c| c[1].split(',').map(sql_qualified).collect::<Vec<_>>()),
    );
    parents
}

pub fn sql_table_column(text: &str, create: usize, column: &str, quoted: bool) -> Option<usize> {
    let (code, _) = sql_code(text);
    let from: usize = code
        .split_inclusive('\n')
        .take(create - 1)
        .map(str::len)
        .sum();
    let rest = code.get(from..)?;
    let c = regex::escape(column);
    let select = Regex::new(r"(?is)^[^;(]*?\sAS\s+SELECT\s")
        .expect("a valid pattern")
        .find(rest)
        .map(|m| from + m.end());
    let (item, mut depth, open, mut start) = if let Some(at) = select {
        let item = format!(r#"(?is)(?:\bAS\s+|^\s*(?:{SQL_IDENT}\s*\.\s*)*)("{c}"|{c})\s*$"#);
        (item, 1_usize, at, at)
    } else {
        let open = from + rest.find('(')?;
        let head = code.get(from..open)?;
        if head.contains(';')
            || Regex::new(r"(?i)\sAS\b")
                .expect("a valid pattern")
                .is_match(head)
        {
            return None;
        }
        (
            format!(r#"(?i)^\s*("{c}"|{c})\s+[A-Za-z]"#),
            0,
            open,
            open + 1,
        )
    };
    let item = Regex::new(&item).expect("an escaped name keeps it valid");
    let from_word = Regex::new(r"(?i)^FROM\b").expect("a valid pattern");
    let fold = |n: &str, q: bool| {
        if q {
            n.to_owned()
        } else {
            n.to_ascii_lowercase()
        }
    };
    let wanted = fold(column, quoted);
    let b = code.as_bytes();
    let mut found = Vec::new();
    for (i, &c) in b.iter().enumerate().skip(open) {
        let ends = select.is_some()
            && depth == 1
            && (c == b';'
                || matches!(c, b'f' | b'F')
                    && from_word.is_match(code.get(i..)?)
                    && !i
                        .checked_sub(1)
                        .and_then(|p| b.get(p))
                        .is_some_and(|p| p.is_ascii_alphanumeric() || *p == b'_'));
        match c {
            _ if ends || matches!(c, b')' | b',') && depth == 1 => {
                let piece = code.get(start..i)?;
                if let Some(m) = item.captures(piece).and_then(|m| m.get(1)) {
                    let line1 = code.get(..start + m.start())?.matches('\n').count() + 1;
                    let spelled = m.as_str();
                    let unquoted = spelled.trim_matches('"');
                    found.push((
                        fold(unquoted, unquoted.len() < spelled.len()) == wanted,
                        line1,
                    ));
                }
                if c != b',' {
                    break;
                }
                start = i + 1;
            }
            b'(' => depth += 1,
            b')' => depth = depth.saturating_sub(1),
            b';' => break,
            _ => {}
        }
    }
    found
        .iter()
        .find(|f| f.0)
        .or_else(|| found.first().filter(|_| !quoted))
        .map(|f| f.1)
}
