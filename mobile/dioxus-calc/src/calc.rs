//! The calculator itself, ported function by function from Quillo Calc's `calc.qwe`
//! (quillo: mobile/examples/calculator/calc.qwe). One value `Calc` (what the screen holds)
//! and `press(c, key)`, which gives the next one. Numbers are decimals, so 0.1 + 0.2 is 0.3.
//!
//! Keys: "0" to "9", ".", "+", "-", "*", "/", "=", "ac", "neg", "pct", "del".

use jiff::civil::Date;
use jiff::tz::TimeZone;
use rust_decimal::{Decimal, RoundingStrategy};
use serde::Serialize;
use serde_json::Value;
use std::str::FromStr;

#[derive(Clone, PartialEq, Debug)]
pub struct Done {
    pub expr: String,
    pub result: String,
    pub value: String,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Calc {
    pub entry: String,
    pub val: Option<Decimal>,
    pub acc: Option<Decimal>,
    pub op: Option<String>,
    pub fresh: bool,
    pub rep_op: Option<String>,
    pub rep_arg: Option<Decimal>,
    pub error: bool,
    pub expr: Vec<String>,
    pub done: Option<Done>,
}

pub fn start() -> Calc {
    Calc { entry: "0".into(), val: None, acc: None, op: None, fresh: true, rep_op: None, rep_arg: None, error: false, expr: vec![], done: None }
}

fn dec_i(n: i64) -> Decimal {
    Decimal::from(n)
}

/// Text as a decimal, as Quillo's `dec(text)` reads it: digits, a sign, a point, an exponent.
pub fn dec(text: &str) -> Option<Decimal> {
    let t = text.trim();
    if t.is_empty() {
        return None;
    }
    if t.contains(['e', 'E']) {
        return Decimal::from_scientific(t).ok();
    }
    // "5." and ".5" are numbers here, as they are there.
    let mut s = t.to_string();
    if s.ends_with('.') {
        s.pop();
    }
    if s.starts_with('.') {
        s.insert(0, '0');
    } else if s.starts_with("-.") || s.starts_with("+.") {
        s.insert(1, '0');
    }
    Decimal::from_str(&s).ok()
}

/// The largest number the screen takes: twelve digits.
pub fn fit(r: Decimal) -> Option<Decimal> {
    if r.abs() > dec_i(999_999_999_999) { None } else { Some(r) }
}

/// a op b, or None where there is no answer (a division by zero, too many digits).
pub fn apply(a: Decimal, op: &str, b: Decimal) -> Option<Decimal> {
    match op {
        "+" => fit(a.checked_add(b)?),
        "-" => fit(a.checked_sub(b)?),
        "*" => fit(a.checked_mul(b)?),
        _ => {
            if b.is_zero() {
                return None;
            }
            fit(a.checked_div(b)?)
        }
    }
}

fn round_half_up(d: Decimal, places: u32) -> Decimal {
    d.round_dp_with_strategy(places, RoundingStrategy::MidpointAwayFromZero)
}

fn strip_zeros(mut s: String) -> String {
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    s
}

/// A number as the screen's digits: twelve at most, no zeros at the end.
pub fn text(d: Decimal) -> String {
    let whole = d.trunc().abs().to_string().len();
    let places = 12usize.saturating_sub(whole) as u32;
    let s = strip_zeros(round_half_up(d, places).to_string());
    if s == "-0" { "0".into() } else { s }
}

/// The number on the screen.
pub fn value(c: &Calc) -> Decimal {
    if let Some(v) = c.val {
        return v;
    }
    let s = c.entry.strip_suffix('.').unwrap_or(&c.entry);
    Decimal::from_str(s).unwrap_or(Decimal::ZERO)
}

fn digits(s: &str) -> usize {
    s.chars().filter(|c| *c != '-' && *c != '.').count()
}

pub fn is_digit(k: &str) -> bool {
    k.len() == 1 && k.as_bytes()[0].is_ascii_digit()
}

fn failed() -> Calc {
    Calc { entry: "Error".into(), error: true, ..start() }
}

/// What the clear key says: "C" while a number is being typed, "AC" otherwise.
pub fn clear_label(c: &Calc) -> &'static str {
    if !c.error && !c.fresh && c.entry != "0" { "C" } else { "AC" }
}

fn is_op(t: &str) -> bool {
    matches!(t, "+" | "-" | "*" | "/")
}

/// A sum as it is shown: "2 + 3 × 4".
pub fn expr(tokens: &[String]) -> String {
    tokens.iter().map(|t| if is_op(t) { sign(t).to_string() } else { show(t) }).collect::<Vec<_>>().join(" ")
}

/// What the history keeps of a finished sum: how it reads, and the answer's own digits.
fn done(tokens: &[String], r: Decimal) -> Done {
    Done { expr: expr(tokens), result: show(&text(r)), value: text(r) }
}

pub fn press(before: &Calc, k: &str) -> Calc {
    let mut c = before.clone();
    c.done = None;
    if c.error {
        if k == "ac" {
            return start();
        }
        if !(is_digit(k) || k == ".") {
            return c;
        }
        return press(&start(), k);
    }
    let typing = !c.fresh && c.val.is_none();
    if is_digit(k) {
        if !typing {
            return Calc { entry: k.into(), val: None, fresh: false, ..c };
        }
        if c.entry == "0" {
            return Calc { entry: k.into(), ..c };
        }
        if c.entry == "-0" {
            return Calc { entry: format!("-{k}"), ..c };
        }
        if digits(&c.entry) >= 9 {
            return c;
        }
        c.entry.push_str(k);
        return c;
    }
    if k == "." {
        if !typing {
            return Calc { entry: "0.".into(), val: None, fresh: false, ..c };
        }
        if c.entry.contains('.') || digits(&c.entry) >= 9 {
            return c;
        }
        c.entry.push('.');
        return c;
    }
    if k == "del" {
        if !typing {
            return c;
        }
        let mut s = c.entry.clone();
        s.pop();
        c.entry = if s.is_empty() || s == "-" { "0".into() } else { s };
        return c;
    }
    if k == "ac" {
        if clear_label(&c) == "C" {
            return Calc { entry: "0".into(), val: None, fresh: true, ..c };
        }
        return start();
    }
    if k == "neg" {
        if let Some(v) = c.val {
            return Calc { entry: text(-v), val: Some(-v), fresh: false, ..c };
        }
        let s = match c.entry.strip_prefix('-') {
            Some(rest) => rest.to_string(),
            None => format!("-{}", c.entry),
        };
        return Calc { entry: s, fresh: false, ..c };
    }
    if k == "pct" {
        let r = value(&c) / dec_i(100);
        return Calc { entry: text(r), val: Some(r), fresh: false, ..c };
    }
    if k == "=" {
        let x = value(&c);
        if let (Some(op), Some(acc)) = (c.op.clone(), c.acc) {
            let Some(r) = apply(acc, &op, x) else { return failed() };
            let mut tokens = c.expr.clone();
            tokens.push(text(x));
            return Calc { entry: text(r), val: Some(r), fresh: true, acc: None, op: None, rep_op: Some(op), rep_arg: Some(x), expr: vec![], done: Some(done(&tokens, r)), ..c };
        }
        if let (Some(op), Some(arg)) = (c.rep_op.clone(), c.rep_arg) {
            let Some(r) = apply(x, &op, arg) else { return failed() };
            let tokens = vec![text(x), op, text(arg)];
            return Calc { entry: text(r), val: Some(r), fresh: true, done: Some(done(&tokens, r)), ..c };
        }
        return Calc { entry: text(x), val: Some(x), fresh: true, ..c };
    }
    // An operator. With one waiting and a second number given, that one is worked out first.
    // Right after another operator, it takes that one's place.
    if c.op.is_some() && c.fresh {
        c.expr.pop();
        c.expr.push(k.into());
        c.op = Some(k.into());
        return c;
    }
    let x = value(&c);
    if let (Some(op), Some(acc)) = (c.op.clone(), c.acc) {
        let Some(r) = apply(acc, &op, x) else { return failed() };
        let mut tokens = c.expr.clone();
        tokens.push(text(x));
        tokens.push(k.into());
        return Calc { entry: text(r), val: Some(r), fresh: true, acc: Some(r), op: Some(k.into()), rep_op: None, rep_arg: None, expr: tokens, ..c };
    }
    Calc { entry: text(x), val: Some(x), acc: Some(x), op: Some(k.into()), fresh: true, rep_op: None, rep_arg: None, expr: vec![text(x), k.into()], ..c }
}

// The history: finished sums, the newest first, fifty at most. Each has an `id`, a `name`
// the person may give it, and `locked`: a locked sum stays when the history is cleared, and
// is not the one dropped when a fifty-first comes. `at` is when it was worked out
// (milliseconds since 1970, 0 when not known), and `past` what it held before each Save,
// the latest first, each with its own `at`: twenty at most.

#[derive(Clone, PartialEq, Debug, Serialize)]
pub struct Version {
    pub expr: String,
    pub result: String,
    pub value: String,
    pub at: i64,
}

#[derive(Clone, PartialEq, Debug, Serialize)]
pub struct Item {
    pub name: String,
    pub value: String,
}

#[derive(Clone, PartialEq, Debug, Serialize)]
pub struct Repeat {
    pub every: String,
    pub from: i64,
    pub until: Option<i64>,
    pub through: i64,
}

#[derive(Clone, PartialEq, Debug, Serialize)]
pub struct Sum {
    pub id: i64,
    pub expr: String,
    pub result: String,
    pub value: String,
    pub name: String,
    pub locked: bool,
    pub at: i64,
    pub past: Vec<Version>,
    pub tags: Vec<String>,
    pub items: Option<Vec<Item>>,
    pub remind: Option<i64>,
    pub repeat: Option<Repeat>,
    pub notes: Vec<String>,
}

#[derive(Clone, PartialEq, Debug, Serialize)]
pub struct Memo {
    pub key: String,
    pub text: String,
}

pub type History = Vec<Sum>;

fn map_one(history: &[Sum], id: i64, f: impl Fn(&Sum) -> Sum) -> History {
    history.iter().map(|h| if h.id == id { f(h) } else { h.clone() }).collect()
}

fn version_of(h: &Sum) -> Version {
    Version { expr: h.expr.clone(), result: h.result.clone(), value: h.value.clone(), at: h.at }
}

fn past_with(h: &Sum) -> Vec<Version> {
    let mut past = vec![version_of(h)];
    past.extend(h.past.iter().cloned());
    past.truncate(20);
    past
}

pub fn history_add(history: &[Sum], d: &Done, at: i64) -> History {
    let id = 1 + history.iter().map(|h| h.id).max().unwrap_or(0).max(0);
    let mut all = vec![Sum { id, expr: d.expr.clone(), result: d.result.clone(), value: d.value.clone(), name: String::new(), locked: false, at, past: vec![], tags: vec![], items: None, remind: None, repeat: None, notes: vec![] }];
    all.extend(history.iter().cloned());
    if all.len() <= 50 {
        return all;
    }
    // Over fifty: the oldest that is not locked goes.
    let drop = all.iter().filter(|h| !h.locked).last().map(|h| h.id);
    all.into_iter().filter(|h| Some(h.id) != drop).collect()
}

/// A name as it is kept: forty characters at most.
pub fn name(text: &str) -> String {
    text.chars().take(40).collect()
}

pub fn history_rename(history: &[Sum], id: i64, n: &str) -> History {
    map_one(history, id, |h| Sum { name: name(n), ..h.clone() })
}

/// Locks or frees one sum. A fiftieth lock is refused: one place stays free for new sums.
pub fn history_lock(history: &[Sum], id: i64, on: bool) -> History {
    if on && history.iter().filter(|h| h.locked).count() >= 49 {
        return history.to_vec();
    }
    map_one(history, id, |h| Sum { locked: on, ..h.clone() })
}

pub fn history_find(history: &[Sum], id: i64) -> Option<&Sum> {
    history.iter().find(|h| h.id == id)
}

/// Save: a sum opened from the history takes a new sum's figures, and keeps its place,
/// its name and its lock. What it held goes to the front of its `past`.
pub fn history_update(history: &[Sum], id: i64, d: &Done, at: i64) -> History {
    map_one(history, id, |h| Sum { expr: d.expr.clone(), result: d.result.clone(), value: d.value.clone(), at, past: past_with(h), ..h.clone() })
}

/// A sum's own history: what it holds now, then what it held, the latest first.
pub fn versions(h: &Sum) -> Vec<Version> {
    let mut v = vec![version_of(h)];
    v.extend(h.past.iter().cloned());
    v
}

fn list_total(items: &[Item]) -> Option<Decimal> {
    let mut total = Decimal::ZERO;
    for i in items {
        total = total.checked_add(dec(&i.value)?)?;
    }
    Some(total)
}

/// A list's figures with these items, or None when their total is past what the screen takes.
fn listed_figures(items: &[Item]) -> Option<(String, String, String)> {
    let total = fit(list_total(items)?)?;
    let e = if items.len() == 1 { "1 item".to_string() } else { format!("{} items", items.len()) };
    Some((e, show(&text(total)), text(total)))
}

fn listed(h: &Sum, items: Vec<Item>, at: i64) -> Option<Sum> {
    let (e, r, v) = listed_figures(&items)?;
    Some(Sum { items: Some(items), expr: e, result: r, value: v, at, ..h.clone() })
}

/// Makes a sum a list: what it held is its first item, under the sum's own figures, and
/// goes to its `past` as at a Save.
pub fn history_list(history: &[Sum], id: i64, at: i64) -> History {
    history
        .iter()
        .map(|h| {
            if h.id != id || h.items.is_some() {
                return h.clone();
            }
            match listed(h, vec![Item { name: h.expr.clone(), value: h.value.clone() }], at) {
                Some(made) => Sum { past: past_with(h), ..made },
                None => h.clone(),
            }
        })
        .collect()
}

/// A list made a plain sum again: it keeps its total.
pub fn history_unlist(history: &[Sum], id: i64) -> History {
    map_one(history, id, |h| Sum { items: None, ..h.clone() })
}

/// Adds an item: the amount is text, as typed or as the screen's number. Nothing changes
/// when it is not a number, the list is full, or the total would not fit.
pub fn history_item_add(history: &[Sum], id: i64, n: &str, amount: &str, at: i64) -> History {
    let Some(d) = number(amount) else { return history.to_vec() };
    history
        .iter()
        .map(|h| match &h.items {
            Some(items) if h.id == id && items.len() < 50 => {
                let mut next = items.clone();
                next.push(Item { name: name(n.trim()), value: text(d) });
                listed(h, next, at).unwrap_or_else(|| h.clone())
            }
            _ => h.clone(),
        })
        .collect()
}

pub fn history_item_rename(history: &[Sum], id: i64, index: usize, n: &str) -> History {
    history
        .iter()
        .map(|h| match &h.items {
            Some(items) if h.id == id => {
                let next = items.iter().enumerate().map(|(i, it)| if i == index { Item { name: name(n), value: it.value.clone() } } else { it.clone() }).collect();
                Sum { items: Some(next), ..h.clone() }
            }
            _ => h.clone(),
        })
        .collect()
}

pub fn history_item_remove(history: &[Sum], id: i64, index: usize, at: i64) -> History {
    history
        .iter()
        .map(|h| match &h.items {
            Some(items) if h.id == id && index < items.len() => {
                let next = items.iter().enumerate().filter(|(i, _)| *i != index).map(|(_, it)| it.clone()).collect();
                listed(h, next, at).unwrap_or_else(|| h.clone())
            }
            _ => h.clone(),
        })
        .collect()
}

/// Delete: one sum goes. A locked one stays: it is freed first.
pub fn history_remove(history: &[Sum], id: i64) -> History {
    history.iter().filter(|h| h.id != id || h.locked).cloned().collect()
}

/// A tag as it is kept, or None for text that is none: no "#" in front, no commas, one
/// space between words, twenty characters at most.
pub fn tag(text: &str) -> Option<String> {
    let cleaned = text.replace(['#', ',', '\n'], " ");
    let words: Vec<&str> = cleaned.split(' ').map(|w| w.trim()).filter(|w| !w.is_empty()).collect();
    let t: String = words.join(" ").chars().take(20).collect();
    let t = t.trim().to_string();
    if t.is_empty() { None } else { Some(t) }
}

/// Whether a sum has the tag: "Rent" and "rent" are one tag.
pub fn tagged(h: &Sum, t: &str) -> bool {
    h.tags.iter().any(|x| x.to_lowercase() == t.to_lowercase())
}

/// Tags one sum: five at most, each once.
pub fn history_tag(history: &[Sum], id: i64, text: &str) -> History {
    let Some(t) = tag(text) else { return history.to_vec() };
    history
        .iter()
        .map(|h| {
            if h.id == id && h.tags.len() < 5 && !tagged(h, &t) {
                let mut tags = h.tags.clone();
                tags.push(t.clone());
                Sum { tags, ..h.clone() }
            } else {
                h.clone()
            }
        })
        .collect()
}

pub fn history_untag(history: &[Sum], id: i64, t: &str) -> History {
    map_one(history, id, |h| Sum { tags: h.tags.iter().filter(|x| x.to_lowercase() != t.to_lowercase()).cloned().collect(), ..h.clone() })
}

/// Every tag in use, each once (as first written), in the alphabet's order.
pub fn tags(history: &[Sum]) -> Vec<String> {
    let mut seen: Vec<String> = vec![];
    for h in history {
        for t in &h.tags {
            if !seen.iter().any(|s| s.to_lowercase() == t.to_lowercase()) {
                seen.push(t.clone());
            }
        }
    }
    seen.sort_by_key(|t| t.to_lowercase());
    seen
}

/// The sums with a tag; all of them when the tag is None.
pub fn history_with(history: &[Sum], t: Option<&str>) -> History {
    match t {
        None => history.to_vec(),
        Some(t) => history.iter().filter(|h| tagged(h, t)).cloned().collect(),
    }
}

/// Clear: every sum goes but the locked ones. With a tag, only that tag's sums go.
pub fn history_clear(history: &[Sum], t: Option<&str>) -> History {
    history.iter().filter(|h| h.locked || t.is_some_and(|t| !tagged(h, t))).cloned().collect()
}

pub fn history_free(history: &[Sum], t: Option<&str>) -> usize {
    history_with(history, t).iter().filter(|h| !h.locked).count()
}

// Reminders. `remind` is the time a sum is due (milliseconds since 1970), set for a time to
// come, a year ahead at most. `repeat` is { every, from, until, through }: `every` a day, a
// week, a month or a year; `from` the first time, which the later ones are counted from;
// `until` the last moment one may come; `through` the time up to which the phone has been
// given its notifications.

pub fn remind_at(at: i64, now: i64) -> Option<i64> {
    if at > now && at - now <= 31_622_400_000 { Some(at) } else { None }
}

pub fn every(text: &str) -> Option<&'static str> {
    ["day", "week", "month", "year"].into_iter().find(|e| *e == text)
}

/// A zone by its name ("Asia/Manila"), or an offset ("+08:00"); UTC for anything else.
pub fn zone(name: &str) -> TimeZone {
    if let Some(tz) = offset_zone(name) {
        return tz;
    }
    TimeZone::get(name).unwrap_or(TimeZone::UTC)
}

fn offset_zone(name: &str) -> Option<TimeZone> {
    let b = name.as_bytes();
    if b.len() != 6 || (b[0] != b'+' && b[0] != b'-') || b[3] != b':' {
        return None;
    }
    let h: i32 = name[1..3].parse().ok()?;
    let m: i32 = name[4..6].parse().ok()?;
    let secs = (h * 3600 + m * 60) * if b[0] == b'-' { -1 } else { 1 };
    Some(TimeZone::fixed(jiff::tz::Offset::from_seconds(secs).ok()?))
}

pub fn valid_zone(name: &str) -> bool {
    !name.is_empty() && TimeZone::get(name).is_ok()
}

fn zoned(ms: i64, tz: &TimeZone) -> jiff::Zoned {
    jiff::Timestamp::from_millisecond(ms).unwrap_or(jiff::Timestamp::UNIX_EPOCH).to_zoned(tz.clone())
}

/// The instant a day and a time of its clock name in a zone, in milliseconds.
fn at_ms(day: Date, hour: i8, minute: i8, tz: &TimeZone) -> i64 {
    tz.to_zoned(day.at(hour, minute, 0, 0)).map(|z| z.timestamp().as_millisecond()).unwrap_or(0)
}

/// A day as text, "2026-12-11", read strictly; None for anything else.
pub fn parse_day(text: &str) -> Option<Date> {
    let b = text.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return None;
    }
    if !b.iter().enumerate().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit()) {
        return None;
    }
    Date::new(text[0..4].parse().ok()?, text[5..7].parse().ok()?, text[8..10].parse().ok()?).ok()
}

fn add_days(d: Date, n: i64) -> Date {
    jiff::Span::new().try_days(n).ok().and_then(|s| d.checked_add(s).ok()).unwrap_or(d)
}

fn add_months(d: Date, n: i64) -> Date {
    jiff::Span::new().try_months(n).ok().and_then(|s| d.checked_add(s).ok()).unwrap_or(d)
}

fn add_years(d: Date, n: i64) -> Date {
    jiff::Span::new().try_years(n).ok().and_then(|s| d.checked_add(s).ok()).unwrap_or(d)
}

/// The nth time of a cycle after its first, at the same hour on the zone's own clock
/// (daylight saving included). A day past a month's end is that month's last day.
pub fn occurrence(from: i64, every: &str, n: i64, tz: &TimeZone) -> i64 {
    if n == 0 {
        return from;
    }
    let t = zoned(from, tz);
    let d = t.date();
    let to = match every {
        "day" => add_days(d, n),
        "week" => add_days(d, 7 * n),
        "month" => add_months(d, n),
        _ => add_years(d, n),
    };
    at_ms(to, t.hour(), t.minute(), tz) + t.second() as i64 * 1000 + from.rem_euclid(1000)
}

/// The first time of a cycle that is later than `after`.
pub fn remind_after(from: i64, every: &str, after: i64, tz: &TimeZone) -> i64 {
    // the longest a cycle's step can be: counting by it never starts past the answer
    let span: i64 = match every {
        "day" => 90_000_000,
        "week" => 608_400_000,
        "month" => 2_682_000_000,
        _ => 31_626_000_000,
    };
    let mut n = (after - from).div_euclid(span).max(0);
    while occurrence(from, every, n, tz) <= after {
        n += 1;
    }
    occurrence(from, every, n, tz)
}

/// Sets one sum's reminder, once or as a cycle with an end or none. Nothing changes for a
/// time that is not one to come, or an end that is before the first time.
pub fn history_remind(history: &[Sum], id: i64, at: i64, now: i64, ev: &str, until: Option<i64>) -> History {
    let Some(due) = remind_at(at, now) else { return history.to_vec() };
    let cycle = every(ev);
    if cycle.is_some() && until.is_some_and(|u| u < due) {
        return history.to_vec();
    }
    let repeat = cycle.map(|e| Repeat { every: e.to_string(), from: due, until, through: 0 });
    map_one(history, id, |h| Sum { remind: Some(due), repeat: repeat.clone(), notes: vec![], ..h.clone() })
}

pub fn history_unremind(history: &[Sum], id: i64) -> History {
    map_one(history, id, |h| Sum { remind: None, repeat: None, notes: vec![], ..h.clone() })
}

/// Done: a due reminder that repeats moves to its next time to come. Past its end it is
/// over, and goes. One that comes once, or is not due, is left as it is.
pub fn history_remind_done(history: &[Sum], id: i64, now: i64, tz: &TimeZone) -> History {
    history
        .iter()
        .map(|h| match &h.repeat {
            Some(r) if h.id == id && is_due(h, now) => {
                let next = remind_after(r.from, &r.every, now, tz);
                if r.until.is_some_and(|u| next > u) {
                    Sum { remind: None, repeat: None, notes: vec![], ..h.clone() }
                } else {
                    Sum { remind: Some(next), ..h.clone() }
                }
            }
            _ => h.clone(),
        })
        .collect()
}

/// The times to come of a sum's reminder, the nearest first: one for a reminder that comes
/// once, `count` at most for one that repeats, none past its end.
pub fn upcoming(h: &Sum, now: i64, tz: &TimeZone, count: usize) -> Vec<i64> {
    let Some(remind) = h.remind else { return vec![] };
    let Some(r) = &h.repeat else { return if remind > now { vec![remind] } else { vec![] } };
    let mut out = vec![];
    let mut t = remind_after(r.from, &r.every, now, tz);
    while out.len() < count && r.until.is_none_or(|u| t <= u) {
        out.push(t);
        t = remind_after(r.from, &r.every, t, tz);
    }
    out
}

/// Notes what the phone was given for one sum's reminder: the ids of its notifications
/// (`notes`, the twenty latest), and for a cycle the time they reach.
pub fn history_notified(history: &[Sum], id: i64, through: i64, ids: &[String]) -> History {
    history
        .iter()
        .map(|h| {
            if h.id != id || h.remind.is_none() {
                return h.clone();
            }
            let mut notes = h.notes.clone();
            notes.extend(ids.iter().filter(|i| !i.is_empty()).cloned());
            if h.notes.len() + ids.len() > 20 {
                let keep = notes.len().min(20);
                notes = notes[notes.len() - keep..].to_vec();
            }
            Sum { notes, repeat: h.repeat.as_ref().map(|r| Repeat { through, ..r.clone() }), ..h.clone() }
        })
        .collect()
}

/// Every notification id the history holds.
pub fn notes(history: &[Sum]) -> Vec<String> {
    history.iter().flat_map(|h| h.notes.iter().cloned()).collect()
}

/// The ids a change left behind: in the history before it and in none of its sums after.
pub fn notes_gone(before: &[Sum], after: &[Sum]) -> Vec<String> {
    let kept = notes(after);
    notes(before).into_iter().filter(|i| !kept.contains(i)).collect()
}

/// An end date ("2027-03-31") as the last moment of that day in the zone.
pub fn until(text: &str, tz: &TimeZone) -> Option<i64> {
    Some(at_ms(parse_day(text)?, 23, 59, tz) + 59_999)
}

/// A zone for a phone that does not name its own: the minutes its clock is ahead of UTC
/// as an offset, "+08:00".
pub fn zone_offset(minutes: i64) -> String {
    if minutes == 0 || minutes.abs() > 1439 {
        return "UTC".into();
    }
    format!("{}{:02}:{:02}", if minutes < 0 { "-" } else { "+" }, minutes.abs() / 60, minutes.abs() % 60)
}

pub fn is_due(h: &Sum, now: i64) -> bool {
    h.remind.is_some_and(|r| r <= now)
}

/// The sums whose reminder's time has passed.
pub fn due(history: &[Sum], now: i64) -> usize {
    history.iter().filter(|h| is_due(h, now)).count()
}

/// The whole seconds from now to a reminder, for the phone's notification: one at least.
pub fn remind_seconds(at: i64, now: i64) -> i64 {
    if at - now <= 1000 { 1 } else { (at - now + 999).div_euclid(1000) }
}

/// What the phone's notification says of a sum.
pub fn remind_text(h: &Sum) -> String {
    if h.name.is_empty() { format!("{} = {}", h.expr, h.result) } else { format!("{}: {}", h.name, h.result) }
}

// The calendar: the reminders by the day they come on, with each day's total. A day is
// text, "2026-12-11", on the zone's own clock.

pub fn day_of(at: i64, tz: &TimeZone) -> String {
    zoned(at, tz).date().to_string()
}

/// The first moment of a day in the zone.
pub fn day_start(day: &str, tz: &TimeZone) -> i64 {
    parse_day(day).map(|d| at_ms(d, 0, 0, tz)).unwrap_or(0)
}

/// The times a sum's reminder comes from `from` up to `to` (not `to` itself).
fn times(h: &Sum, from: i64, to: i64, tz: &TimeZone) -> Vec<i64> {
    let Some(remind) = h.remind else { return vec![] };
    if to <= from {
        return vec![];
    }
    let Some(r) = &h.repeat else { return if remind >= from && remind < to { vec![remind] } else { vec![] } };
    let last = r.until.map_or(to - 1, |u| u.min(to - 1));
    let mut t = if remind >= from { remind } else { remind_after(r.from, &r.every, from - 1, tz) };
    let mut out = vec![];
    while t <= last && out.len() < 400 {
        out.push(t);
        t = remind_after(r.from, &r.every, t, tz);
    }
    out
}

#[derive(Clone, PartialEq, Debug)]
pub struct Entry {
    pub at: i64,
    pub day: String,
    pub id: i64,
    pub value: String,
}

/// Every reminder that comes in a span, the earliest first.
pub fn agenda(history: &[Sum], from: i64, to: i64, tz: &TimeZone) -> Vec<Entry> {
    let mut out = vec![];
    for h in history {
        for t in times(h, from, to, tz) {
            out.push(Entry { at: t, day: day_of(t, tz), id: h.id, value: h.value.clone() });
        }
    }
    out.sort_by_key(|e| (e.at, -e.id));
    out
}

/// How many of an agenda's reminders come on the days that start with `prefix`, and their
/// total as the screen's digits.
pub fn agenda_total(agenda: &[Entry], prefix: &str) -> (usize, String) {
    let on: Vec<&Entry> = agenda.iter().filter(|e| e.day.starts_with(prefix)).collect();
    let mut total = Decimal::ZERO;
    for e in &on {
        total += dec(&e.value).unwrap_or(Decimal::ZERO);
    }
    (on.len(), text(total))
}

#[derive(Clone, PartialEq, Debug)]
pub struct DayTotal {
    pub day: String,
    pub count: usize,
    pub total: String,
}

/// The agenda by day, the days in order, only those with a reminder.
pub fn agenda_days(agenda: &[Entry]) -> Vec<DayTotal> {
    let mut out: Vec<(String, usize, Decimal)> = vec![];
    for e in agenda {
        let v = dec(&e.value).unwrap_or(Decimal::ZERO);
        match out.last_mut() {
            Some(last) if last.0 == e.day => {
                last.1 += 1;
                last.2 += v;
            }
            _ => out.push((e.day.clone(), 1, v)),
        }
    }
    out.into_iter().map(|(day, count, sum)| DayTotal { day, count, total: text(sum) }).collect()
}

/// 1 for Monday to 7 for Sunday.
pub fn weekday(day: &str) -> i64 {
    parse_day(day).map_or(1, |d| d.weekday().to_monday_one_offset() as i64)
}

pub fn day_number(day: &str) -> i64 {
    parse_day(day).map_or(0, |d| d.day() as i64)
}

fn shift(day: &str, n: i64) -> String {
    parse_day(day).map_or_else(|| day.to_string(), |d| add_days(d, n).to_string())
}

/// The day a week starts on: `FIRST` is 7 for Sunday, as the phone's calendar here.
const FIRST: i64 = 7;

pub fn week_start(day: &str) -> String {
    shift(day, -((weekday(day) - FIRST + 7) % 7))
}

/// The seven days of the week a day is in.
pub fn week(day: &str) -> Vec<String> {
    let start = week_start(day);
    (0..7).map(|i| shift(&start, i)).collect()
}

/// The weeks a month's page shows: whole weeks, four to six of them.
pub fn month(day: &str) -> Vec<Vec<String>> {
    let m = day.get(0..7).unwrap_or("").to_string();
    let first = parse_day(day).map_or_else(|| day.to_string(), |d| d.first_of_month().to_string());
    let mut start = week_start(&first);
    let mut out: Vec<Vec<String>> = vec![];
    while out.is_empty() || start.get(0..7) == Some(m.as_str()) {
        out.push((0..7).map(|i| shift(&start, i)).collect());
        start = shift(&start, 7);
        if out.len() > 6 {
            break;
        }
    }
    out
}

/// The days a view shows, as its first day and the day after its last.
pub fn cal_span(page: &str, day: &str) -> (String, String) {
    if page == "day" {
        return (day.to_string(), shift(day, 1));
    }
    if page == "week" {
        return (week_start(day), shift(&week_start(day), 7));
    }
    let weeks = month(day);
    (weeks[0][0].clone(), shift(&weeks[weeks.len() - 1][6], 1))
}

/// A day the calendar goes to: text that is a date from 2000 to 2099.
pub fn cal_day(text: &str) -> Option<String> {
    parse_day(text)?;
    if text >= "2000-01-01" && text <= "2099-12-31" { Some(text.to_string()) } else { None }
}

/// The day shown after going `n` pages on (back, when negative).
pub fn cal_move(page: &str, day: &str, n: i64) -> String {
    let Some(d) = parse_day(day) else { return day.to_string() };
    let to = match page {
        "day" => add_days(d, n),
        "week" => add_days(d, 7 * n),
        _ => add_months(d, n),
    };
    cal_day(&to.to_string()).unwrap_or_else(|| day.to_string())
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
/// The names of the days from Monday.
pub const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

/// A day as "11 Dec", with its year when asked.
fn day_text(day: &str, year: bool) -> String {
    let Some(d) = parse_day(day) else { return String::new() };
    let m = &MONTHS[d.month() as usize - 1][0..3];
    if year { format!("{} {} {}", d.day(), m, d.year()) } else { format!("{} {}", d.day(), m) }
}

/// What a page of the calendar is called: "Fri, 11 Dec 2026", "6 – 12 Dec 2026",
/// "December 2026".
pub fn cal_title(page: &str, day: &str) -> String {
    let Some(d) = parse_day(day) else { return String::new() };
    if page == "day" {
        return format!("{}, {}", DAYS[weekday(day) as usize - 1], day_text(day, true));
    }
    if page == "month" {
        return format!("{} {}", MONTHS[d.month() as usize - 1], d.year());
    }
    let a = week_start(day);
    let b = shift(&a, 6);
    if a[0..7] == b[0..7] {
        return format!("{} – {}", day_number(&a), day_text(&b, true));
    }
    format!("{} – {}", day_text(&a, a[0..4] != b[0..4]), day_text(&b, true))
}

/// A total short enough for a month's square: "950", "12.5", "1.2K", "3.4M", "2B", "1.5T".
pub fn short(t: &str) -> String {
    let Some(d) = dec(t) else { return String::new() };
    let units = ["", "K", "M", "B", "T"];
    let mut u = 0;
    let mut v = d.abs();
    let k = dec_i(1000);
    while u < 4 && round_half_up(v, if u == 0 { 2 } else { 1 }) >= k {
        v /= k;
        u += 1;
    }
    let s = strip_zeros(round_half_up(v, if u == 0 { 2 } else { 1 }).to_string());
    format!("{}{}{}", if d.is_sign_negative() && !d.is_zero() && s != "0" { "-" } else { "" }, s, units[u])
}

// A note may be written for any day, week or month of the calendar: { key, text }, the one
// written last first. A day's key is the day, a week's is "w" and its first day, a month's
// is "2026-12". Five hundred notes at most, of five hundred characters each.

pub fn memo_key(page: &str, day: &str) -> Option<String> {
    cal_day(day)?;
    match page {
        "day" => Some(day.to_string()),
        "week" => Some(format!("w{}", week_start(day))),
        "month" => Some(day[0..7].to_string()),
        _ => None,
    }
}

fn memo_is_key(key: &str) -> bool {
    match key.len() {
        10 => cal_day(key).is_some(),
        11 => key.starts_with('w') && key.get(1..11).is_some_and(|d| cal_day(d).is_some()),
        7 => cal_day(&format!("{key}-01")).is_some(),
        _ => false,
    }
}

fn memo_text(text: &str) -> String {
    text.chars().take(500).collect()
}

pub fn memo_of(memos: &[Memo], key: &str) -> String {
    memos.iter().find(|m| m.key == key).map(|m| m.text.clone()).unwrap_or_default()
}

/// Writes the note of a key; one that is empty, or only spaces, takes the note away.
pub fn memo_set(memos: &[Memo], key: &str, text: &str) -> Vec<Memo> {
    if !memo_is_key(key) {
        return memos.to_vec();
    }
    let rest: Vec<Memo> = memos.iter().filter(|m| m.key != key).cloned().collect();
    let kept = memo_text(text);
    if kept.trim().is_empty() {
        return rest;
    }
    let mut out = vec![Memo { key: key.to_string(), text: kept }];
    out.extend(rest);
    out.truncate(500);
    out
}

/// Saved notes, held to what notes are: one a key, none empty.
pub fn memos_clean(saved: &Value) -> Vec<Memo> {
    let Some(list) = saved.as_array() else { return vec![] };
    let mut out: Vec<Memo> = vec![];
    for m in list {
        let (Some(key), Some(text)) = (m.get("key").and_then(Value::as_str), m.get("text").and_then(Value::as_str)) else { continue };
        if out.len() < 500 && m.is_object() && memo_is_key(key) && !text.trim().is_empty() && !out.iter().any(|o| o.key == key) {
            out.push(Memo { key: key.to_string(), text: memo_text(text) });
        }
    }
    out
}

fn tags_clean(saved: Option<&Value>) -> Vec<String> {
    let Some(list) = saved.and_then(Value::as_array) else { return vec![] };
    let mut out: Vec<String> = vec![];
    for t in list {
        if let Some(t) = t.as_str().and_then(tag) {
            if out.len() < 5 && !out.iter().any(|s| s.to_lowercase() == t.to_lowercase()) {
                out.push(t);
            }
        }
    }
    out
}

fn items_clean(saved: Option<&Value>) -> Option<Vec<Item>> {
    let list = saved?.as_array()?;
    let mut out = vec![];
    for i in list {
        let (Some(n), Some(v)) = (i.get("name").and_then(Value::as_str), i.get("value").and_then(Value::as_str)) else { continue };
        let Some(d) = number(v) else { continue };
        if out.len() < 50 {
            out.push(Item { name: name(n.trim()), value: text(d) });
        }
    }
    Some(out)
}

/// A sum's figures from a saved value: three texts, the last a number.
fn figures(h: &Value) -> Option<(String, String, String)> {
    let e = h.get("expr")?.as_str()?;
    let r = h.get("result")?.as_str()?;
    let v = h.get("value")?.as_str()?;
    dec(v)?;
    Some((e.to_string(), r.to_string(), v.to_string()))
}

fn saved_at(v: Option<&Value>) -> i64 {
    v.and_then(Value::as_i64).filter(|n| *n > 0).unwrap_or(0)
}

fn repeat_clean(saved: Option<&Value>, remind: Option<i64>) -> Option<Repeat> {
    remind?;
    let s = saved?;
    let e = every(s.get("every")?.as_str()?)?;
    let from = s.get("from")?.as_i64().filter(|n| *n > 0)?;
    let until = s.get("until").and_then(Value::as_i64).filter(|u| *u >= from);
    Some(Repeat { every: e.to_string(), from, until, through: saved_at(s.get("through")) })
}

fn notes_clean(saved: Option<&Value>, remind: Option<i64>) -> Vec<String> {
    let (Some(_), Some(list)) = (remind, saved.and_then(Value::as_array)) else { return vec![] };
    list.iter().filter_map(Value::as_str).filter(|i| !i.is_empty() && i.chars().count() <= 64).take(20).map(str::to_string).collect()
}

/// What was read back from the phone's storage, held to what a history is: anything else
/// (another program's value under the same key, a broken save) is left out, and the ids
/// are given again.
pub fn history_clean(saved: &Value) -> History {
    let Some(list) = saved.as_array() else { return vec![] };
    let kept: Vec<(&Value, (String, String, String))> = list.iter().filter_map(|h| figures(h).map(|f| (h, f))).take(50).collect();
    let n = kept.len() as i64;
    let mut out: History = vec![];
    for (i, (h, f)) in kept.into_iter().enumerate() {
        let past: Vec<Version> = h
            .get("past")
            .and_then(Value::as_array)
            .map(|p| p.iter().filter_map(|v| figures(v).map(|(e, r, val)| Version { expr: e, result: r, value: val, at: saved_at(v.get("at")) })).take(20).collect())
            .unwrap_or_default();
        let items = items_clean(h.get("items"));
        // a list whose saved total would not fit is read as a plain sum
        let as_list = items.as_ref().and_then(|it| listed_figures(it));
        let (e, r, v) = as_list.clone().unwrap_or(f);
        let remind = h.get("remind").and_then(Value::as_i64).filter(|n| *n > 0);
        out.push(Sum {
            items: if as_list.is_some() { items } else { None },
            id: n - i as i64,
            expr: e,
            result: r,
            value: v,
            name: h.get("name").and_then(Value::as_str).map(|s| name(s.trim())).unwrap_or_default(),
            locked: h.get("locked").and_then(Value::as_bool) == Some(true),
            tags: tags_clean(h.get("tags")),
            remind,
            repeat: repeat_clean(h.get("repeat"), remind),
            notes: notes_clean(h.get("notes"), remind),
            at: saved_at(h.get("at")),
            past,
        });
    }
    // 49 locks at most: the oldest locks past that are freed.
    let mut locks = 0;
    for h in out.iter_mut() {
        if h.locked {
            locks += 1;
            if locks > 49 {
                h.locked = false;
            }
        }
    }
    out
}

/// The number on the screen as a sum of its own, to be saved with no sum worked. None while
/// the screen says Error, and in the middle of a sum.
pub fn plain(c: &Calc) -> Option<Done> {
    if c.error || c.op.is_some() {
        return None;
    }
    let t = text(value(c));
    Some(Done { expr: show(&t), result: show(&t), value: t })
}

/// An answer from the history, put on the screen as a number to go on with.
pub fn recall(c: &Calc, v: &str) -> Calc {
    let Some(d) = dec(v) else { return c.clone() };
    let to = if c.error { start() } else { c.clone() };
    Calc { entry: text(d), val: Some(d), fresh: false, done: None, ..to }
}

/// What Copy gives: the number's own digits, with no commas. None while the screen says Error.
pub fn copy(c: &Calc) -> Option<String> {
    if c.error { None } else { Some(text(value(c))) }
}

/// Pasted text as a number on the screen, or None when it is not one the screen takes.
pub fn paste(c: &Calc, t: &str) -> Option<Calc> {
    Some(recall(c, &text(number(t)?)))
}

/// Text as a number the screen takes, or None.
pub fn number(t: &str) -> Option<Decimal> {
    if t.chars().count() > 60 {
        return None;
    }
    let t = t.trim().replace(',', "").replace('−', "-").replace(' ', "");
    let body = t.strip_prefix('-').unwrap_or(&t);
    let (whole, frac) = match body.split_once('.') {
        Some((w, f)) => (w, f),
        None => (body, ""),
    };
    let all_digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if !all_digits(whole) || !all_digits(frac) || (whole.is_empty() && frac.is_empty()) || (whole.is_empty() && !body.contains('.')) {
        return None;
    }
    fit(dec(&t)?)
}

/// The digits with commas in the whole part: "-1234567.5" is "-1,234,567.5".
pub fn show(entry: &str) -> String {
    if entry == "Error" {
        return entry.to_string();
    }
    let neg = entry.starts_with('-');
    let body = if neg { &entry[1..] } else { entry };
    let (whole, rest) = match body.find('.') {
        Some(dot) => (&body[..dot], &body[dot..]),
        None => (body, ""),
    };
    let mut whole = whole.to_string();
    let mut out = String::new();
    while whole.len() > 3 {
        let cut = whole.len() - 3;
        out = format!(",{}{}", &whole[cut..], out);
        whole.truncate(cut);
    }
    format!("{}{}{}{}", if neg { "-" } else { "" }, whole, out, rest)
}

/// The sign an operator is shown with.
pub fn sign(op: &str) -> &str {
    match op {
        "*" => "×",
        "/" => "÷",
        "-" => "−",
        o => o,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(ks: &[&str]) -> Calc {
        ks.iter().fold(start(), |c, k| press(&c, k))
    }

    #[test]
    fn sums() {
        assert_eq!(keys(&["0", ".", "1", "+", "0", ".", "2", "="]).entry, "0.3");
        assert_eq!(keys(&["1", "/", "3", "*", "3", "="]).entry, "1");
        assert_eq!(keys(&["1", "/", "3", "="]).entry, "0.33333333333");
        assert_eq!(keys(&["2", "+", "3", "*", "4", "="]).entry, "20");
        assert_eq!(keys(&["5", "/", "0", "="]).entry, "Error");
        assert_eq!(keys(&["2", "+", "3", "=", "="]).entry, "8");
        assert_eq!(keys(&["5", "0", "pct"]).entry, "0.5");
        assert_eq!(keys(&["5", "neg", "neg", "neg"]).entry, "-5");
        let d = keys(&["1", "2", "3", "4", "*", "1", "0", "0", "0", "="]).done.unwrap();
        assert_eq!((d.expr.as_str(), d.result.as_str(), d.value.as_str()), ("1,234 × 1,000", "1,234,000", "1234000"));
    }

    #[test]
    fn shows_and_numbers() {
        assert_eq!(show("-1234567.5"), "-1,234,567.5");
        assert_eq!(number(" 1,234.50 ").map(text).as_deref(), Some("1234.5"));
        assert_eq!(number("−5").map(text).as_deref(), Some("-5"));
        assert!(number("1e3").is_none() && number("abc").is_none() && number("").is_none() && number("-").is_none());
        assert_eq!(number(".5").map(text).as_deref(), Some("0.5"));
        assert_eq!(short("1234"), "1.2K");
        assert_eq!(short("950"), "950");
        assert_eq!(short("-3400000"), "-3.4M");
    }

    #[test]
    fn history_and_tags() {
        let d = Done { expr: "1 + 1".into(), result: "2".into(), value: "2".into() };
        let mut h: History = vec![];
        for _ in 0..51 {
            h = history_add(&h, &d, 5);
        }
        assert_eq!(h.len(), 50);
        assert_eq!(h[0].id, 51);
        let h = history_tag(&h, 51, "#Rent, due");
        assert_eq!(h[0].tags, vec!["Rent due"]);
        assert_eq!(tags(&h), vec!["Rent due"]);
        let h = history_list(&h, 51, 9);
        assert_eq!(h[0].expr, "1 item");
        let h = history_item_add(&h, 51, " food ", "2.50", 10);
        assert_eq!((h[0].expr.as_str(), h[0].value.as_str()), ("2 items", "4.5"));
    }

    #[test]
    fn calendar() {
        let tz = zone("Asia/Manila");
        assert_eq!(week_start("2026-12-11"), "2026-12-06");
        assert_eq!(cal_title("week", "2026-12-11"), "6 – 12 Dec 2026");
        assert_eq!(cal_title("day", "2026-12-11"), "Fri, 11 Dec 2026");
        assert_eq!(cal_title("month", "2026-12-11"), "December 2026");
        assert_eq!(month("2026-12-11").len(), 5);
        let from = day_start("2027-01-31", &tz) + 9 * 3_600_000;
        assert_eq!(day_of(occurrence(from, "month", 1, &tz), &tz), "2027-02-28");
        assert_eq!(day_of(occurrence(from, "month", 2, &tz), &tz), "2027-03-31");
        assert_eq!(zone_offset(480), "+08:00");
        assert_eq!(day_of(0, &zone("+08:00")), "1970-01-01");
    }

    /// The same inputs as a Quillo script gave calc.qwe (`CALC_DIFF_IN`, a JSON file of key
    /// sequences and edge inputs), one line each to `CALC_DIFF_OUT`, to be compared with
    /// what Quillo printed. Skipped when the variables are not set.
    #[test]
    fn differential() {
        let (Ok(input), Ok(output)) = (std::env::var("CALC_DIFF_IN"), std::env::var("CALC_DIFF_OUT")) else { return };
        let data: Value = serde_json::from_str(&std::fs::read_to_string(input).unwrap()).unwrap();
        let strs = |k: &str| -> Vec<String> { data[k].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect() };
        let mut out = String::new();
        for s in data["seqs"].as_array().unwrap() {
            let mut c = start();
            let mut dones = vec![];
            for k in s.as_array().unwrap() {
                c = press(&c, k.as_str().unwrap());
                if let Some(d) = &c.done {
                    dones.push(format!("{}={}={}", d.expr, d.result, d.value));
                }
            }
            out += &format!("K|{}|{}|{}|{}|{}|{}|{}\n", c.entry, show(&c.entry), expr(&c.expr), clear_label(&c), dones.join(";"), plain(&c).map_or("-".to_string(), |p| p.value), copy(&c).unwrap_or("-".to_string()));
        }
        for n in strs("nums") {
            out += &format!("N|{}\n", number(&n).map_or("-".to_string(), text));
        }
        for n in strs("shorts") {
            out += &format!("S|{}\n", short(&n));
        }
        for n in strs("tags") {
            out += &format!("T|{}\n", tag(&n).unwrap_or("-".to_string()));
        }
        for d in strs("days") {
            out += &format!("D|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}\n", week_start(&d), cal_title("day", &d), cal_title("week", &d), cal_title("month", &d), month(&d).len(), month(&d)[0][0], cal_move("month", &d, 1), cal_move("month", &d, -1), cal_move("week", &d, 3), memo_key("week", &d).unwrap_or("null".to_string()));
        }
        for z in strs("zones") {
            let tz = zone(&z);
            for f in data["froms"].as_array().unwrap() {
                let f = f.as_i64().unwrap();
                for e in ["day", "week", "month", "year"] {
                    let day = day_of(f, &tz);
                    out += &format!("O|{}|{}|{}|{}|{}|{}|{}|{}|{}\n", z, f, e, occurrence(f, e, 1, &tz), occurrence(f, e, 7, &tz), remind_after(f, e, f + 40_000_000_000, &tz), day, day_start(&day, &tz), until(&day, &tz).unwrap());
                }
            }
        }
        std::fs::write(output, out).unwrap();
    }
}
