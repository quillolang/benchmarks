//! Dioxus Calc: Quillo Calc (quillo: mobile/examples/calculator/main.qwe) written again in
//! Dioxus, screen for screen, to compare the two on a phone. A pocket calculator, all of it
//! one component. The sums are in calc.rs; its dashboard (the history: the last fifty sums)
//! is kept in the page's localStorage under the same keys and in the same shape.

mod calc;
mod native;
mod style;

use calc::{Calc, Done, History, Memo, Sum};
use dioxus::prelude::*;
use serde_json::Value;

const APP: &str = "Dioxus Calc";

fn main() {
    #[cfg(feature = "mobile")]
    {
        let cfg = dioxus::mobile::Config::new().with_custom_head(style::HEAD.to_string()).with_background_color((0, 0, 0, 255));
        dioxus::LaunchBuilder::new().with_cfg(cfg).launch(Calculator);
    }
    #[cfg(all(feature = "desktop", not(feature = "mobile")))]
    {
        let cfg = dioxus::desktop::Config::new().with_custom_head(style::HEAD.to_string()).with_background_color((0, 0, 0, 255));
        dioxus::LaunchBuilder::new().with_cfg(cfg).launch(Calculator);
    }
    #[cfg(not(any(feature = "desktop", feature = "mobile")))]
    dioxus::launch(Calculator);
}

/// A delete that waits for a yes.
#[derive(Clone, PartialEq)]
struct Pending {
    what: &'static str,
    id: i64,
    tag: String,
    index: usize,
    text: String,
}

#[derive(Clone, Copy)]
struct Ui {
    c: Signal<Calc>,
    history: Signal<History>,
    open: Signal<bool>,
    lit: Signal<String>,            // the key pressed last, and which of the two glows it has
    glow: Signal<&'static str>,
    current: Signal<Option<i64>>,   // the id of the sum opened from the history
    draft: Signal<Option<Done>>,    // the last sum finished while one is open: what Save writes
    saved: Signal<bool>,
    typed: Signal<bool>,            // a key or a paste since the screen's number was last saved or recalled
    asking: Signal<bool>,           // Clear was pressed, and waits for a yes
    menu: Signal<bool>,             // Copy and Paste are showing
    said: Signal<String>,           // what the last copy or paste came to
    pending: Signal<Option<Pending>>,
    closing: Signal<bool>,          // Close was pressed with an answer not saved
    picked: Signal<Option<String>>, // the tag whose sums the history shows
    listing: Signal<Option<i64>>,   // the id of the sum whose list is shown
    item_name: Signal<String>,
    item_amount: Signal<String>,
    looking: Signal<Option<i64>>,   // the id of the sum whose own history is shown
    reminding: Signal<Option<i64>>, // the id of the sum whose reminder is being set
    remind_text: Signal<String>,
    remind_said: Signal<String>,
    remind_every: Signal<String>,
    remind_until: Signal<String>,
    zone: Signal<String>,           // the phone's own time zone, read when the page starts
    cal: Signal<String>,            // "" the sums, or the calendar by "day", "week" or "month"
    cal_day: Signal<String>,        // the day the calendar is at, or "" for today
    memos: Signal<Vec<Memo>>,
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

fn zoned(at: i64, zone: &str) -> jiff::Zoned {
    jiff::Timestamp::from_millisecond(at).unwrap_or(jiff::Timestamp::UNIX_EPOCH).to_zoned(calc::zone(zone))
}

/// A time as the phone writes dates: "Dec 9, 2026 at 11:20 PM".
fn when(at: i64, zone: &str) -> String {
    if at == 0 {
        return "Date not known".into();
    }
    zoned(at, zone).strftime("%b %-d, %Y at %-I:%M\u{202f}%p").to_string()
}

/// A time as a date-and-time field writes it, on the phone's own clock: "2026-12-11T09:30".
fn local(at: i64, zone: &str) -> String {
    zoned(at, zone).strftime("%Y-%m-%dT%H:%M").to_string()
}

fn day_text(at: i64, zone: &str) -> String {
    zoned(at, zone).strftime("%b %-d, %Y").to_string()
}

fn clock(at: i64, zone: &str) -> String {
    zoned(at, zone).strftime("%-I:%M\u{202f}%p").to_string()
}

/// What a date-and-time field holds, as an instant on the phone's own clock.
fn field_time(text: &str, zone: &str) -> Option<i64> {
    let dt: jiff::civil::DateTime = text.parse().ok()?;
    Some(calc::zone(zone).to_zoned(dt).ok()?.timestamp().as_millisecond())
}

fn reminders(n: usize) -> String {
    if n == 1 { "1 reminder".into() } else { format!("{n} reminders") }
}

/// A number saved as it was typed is its own name.
fn label(h: &Sum) -> String {
    if !h.name.is_empty() {
        h.name.clone()
    } else if h.expr == h.result {
        h.result.clone()
    } else {
        format!("{} = {}", h.expr, h.result)
    }
}

async fn js(code: String) -> Option<Value> {
    document::eval(&code).await.ok()
}

fn run_js(code: String) {
    spawn(async move {
        let _ = document::eval(&code).await;
    });
}

fn store(key: &str, json: String) {
    run_js(format!("localStorage.setItem({}, {});", Value::from(key), Value::from(json)));
}

fn blur() {
    run_js("document.activeElement && document.activeElement.blur();".into());
}

fn keep(mut ui: Ui, h: History) {
    // the notifications of a reminder that changed or went are taken back from the phone
    let gone = calc::notes_gone(&ui.history.peek(), &h);
    if native::NATIVE && !gone.is_empty() {
        native::cancel(gone);
    }
    store("calculator.history", serde_json::to_string(&h).unwrap_or_default());
    let current = *ui.current.peek();
    if current.is_some_and(|id| calc::history_find(&h, id).is_none()) {
        // the opened sum was cleared
        ui.current.set(None);
        ui.draft.set(None);
    }
    ui.history.set(h);
}

fn press(mut ui: Ui, k: &str) {
    let c = calc::press(&ui.c.peek(), k);
    ui.saved.set(false);
    ui.typed.set(true);
    ui.menu.set(false);
    ui.closing.set(false);
    ui.said.set(String::new());
    let glow = if *ui.glow.peek() == "glow-a" { "glow-b" } else { "glow-a" };
    ui.glow.set(glow);
    ui.lit.set(k.to_string());
    // A finished sum goes in the history, but with a sum open it waits for Save.
    if let Some(d) = c.done.clone() {
        if ui.current.peek().is_none() {
            let h = calc::history_add(&ui.history.peek(), &d, now());
            keep(ui, h);
        } else {
            ui.draft.set(Some(d));
        }
    }
    ui.c.set(c);
    native::haptic("light"); // a tap felt, in the phone app
}

/// What Save would write: the answer that waits, or the number typed with no sum worked.
fn ready_of(ui: Ui) -> Option<Done> {
    let c = ui.c.peek().clone();
    let plain = if *ui.typed.peek() { calc::plain(&c) } else { None };
    if ui.current.peek().is_some() {
        ui.draft.peek().clone().or(plain)
    } else if c.done.is_none() {
        plain // a finished sum is in the dashboard already
    } else {
        None
    }
}

fn save(mut ui: Ui) {
    let Some(r) = ready_of(ui) else { return };
    let history = ui.history.peek().clone();
    let current = *ui.current.peek();
    match current {
        None => keep(ui, calc::history_add(&history, &r, now())),
        Some(id) => {
            // a list takes the answer as one more item; a plain sum takes its place
            if calc::history_find(&history, id).is_some_and(|h| h.items.is_some()) {
                keep(ui, calc::history_item_add(&history, id, "", &r.value, now()));
            } else {
                keep(ui, calc::history_update(&history, id, &r, now()));
            }
        }
    }
    ui.draft.set(None);
    ui.saved.set(true);
    ui.typed.set(false);
    native::haptic("success");
}

/// Closing the opened sum: an answer not saved over it is kept as a new sum.
fn close_with(mut ui: Ui, left: Option<Done>) {
    ui.current.set(None);
    ui.draft.set(None);
    ui.saved.set(false);
    ui.closing.set(false);
    if let Some(d) = left {
        let h = calc::history_add(&ui.history.peek(), &d, now());
        keep(ui, h);
    }
}

fn close(ui: Ui) {
    let draft = ui.draft.peek().clone();
    close_with(ui, draft);
}

fn copy(mut ui: Ui) {
    ui.menu.set(false);
    let Some(text) = calc::copy(&ui.c.peek()) else {
        ui.said.set("Nothing to copy".into());
        return;
    };
    spawn(async move {
        let r = js(format!("try {{ await navigator.clipboard.writeText({}); return true; }} catch (e) {{ return false; }}", Value::from(text))).await;
        ui.said.set(if r == Some(Value::Bool(true)) { "Copied" } else { "Copy was not allowed" }.into());
    });
}

fn paste(mut ui: Ui) {
    ui.menu.set(false);
    spawn(async move {
        let r = js("try { return await navigator.clipboard.readText(); } catch (e) { return null; }".into()).await;
        let Some(text) = r.as_ref().and_then(Value::as_str) else {
            ui.said.set("Paste was not allowed".into());
            return;
        };
        let next = calc::paste(&ui.c.peek(), text);
        match next {
            None => ui.said.set(if text.trim().is_empty() { "Nothing to paste" } else { "Not a number" }.into()),
            Some(c) => {
                ui.c.set(c);
                ui.said.set("Pasted".into());
                ui.typed.set(true);
                ui.saved.set(false);
            }
        }
    });
}

/// Gives the phone the notifications of one sum's reminder that it does not have yet: ten
/// ahead at most for a cycle. False when the phone refused them.
async fn ahead(ui: Ui, id: i64) -> bool {
    let Some(h) = calc::history_find(&ui.history.peek(), id).cloned() else { return true };
    if !native::NATIVE || h.remind.is_none() {
        return true;
    }
    let t = now();
    let tz = calc::zone(&ui.zone.peek());
    let times: Vec<i64> = calc::upcoming(&h, t, &tz, 10).into_iter().filter(|x| h.repeat.as_ref().is_none_or(|r| *x > r.through)).collect();
    let mut ok = true;
    let mut ids = vec![];
    for x in &times {
        if ok {
            match native::notify(APP, &calc::remind_text(&h), calc::remind_seconds(*x, t)).await {
                Some(i) => ids.push(i),
                None => ok = false,
            }
        }
    }
    if !ids.is_empty() {
        let next = calc::history_notified(&ui.history.peek(), id, times[ids.len() - 1], &ids);
        keep(ui, next);
    }
    ok
}

fn set_remind(mut ui: Ui, id: i64) {
    let zone = ui.zone.peek().clone();
    let tz = calc::zone(&zone);
    let at = field_time(&ui.remind_text.peek(), &zone).unwrap_or(0); // the field's time is the phone's own
    let t = now();
    let every = ui.remind_every.peek().clone();
    let until_text = ui.remind_until.peek().clone();
    let until = if every.is_empty() || until_text.is_empty() { None } else { calc::until(&until_text, &tz) };
    if calc::remind_at(at, t).is_none() {
        ui.remind_said.set("Pick a time to come, a year ahead at most".into());
    } else if !every.is_empty() && !until_text.is_empty() && until.is_none_or(|u| u < at) {
        ui.remind_said.set("The end date is before the reminder".into());
    } else {
        let h = calc::history_remind(&ui.history.peek(), id, at, t, &every, until);
        keep(ui, h);
        ui.reminding.set(None);
        ui.remind_said.set(String::new());
        spawn(async move {
            if !ahead(ui, id).await {
                // refused: it still shows here when due
                ui.reminding.set(Some(id));
                ui.remind_said.set(format!("Notifications are off for {APP}: this one shows in the dashboard only"));
            }
        });
    }
}

fn open_remind(mut ui: Ui, h: &Sum) {
    let zone = ui.zone.peek().clone();
    ui.reminding.set(Some(h.id));
    let at = match h.remind {
        Some(r) if !calc::is_due(h, now()) => r,
        _ => now() + 3_600_000,
    };
    ui.remind_text.set(local(at, &zone));
    ui.remind_every.set(h.repeat.as_ref().map(|r| r.every.clone()).unwrap_or_default());
    ui.remind_until.set(h.repeat.as_ref().and_then(|r| r.until).map(|u| local(u, &zone)[0..10].to_string()).unwrap_or_default());
    ui.remind_said.set(String::new());
    ui.asking.set(false);
    ui.pending.set(None);
}

fn show_cal(mut ui: Ui, view: &str, day: String) {
    ui.cal.set(view.to_string());
    ui.cal_day.set(day);
    ui.asking.set(false);
    ui.pending.set(None);
    ui.reminding.set(None);
}

fn add_item(mut ui: Ui) {
    let Some(id) = *ui.listing.peek() else { return };
    let history = ui.history.peek().clone();
    let before = calc::history_find(&history, id).and_then(|h| h.items.as_ref()).map_or(0, Vec::len);
    let amount = ui.item_amount.peek().clone();
    let next = calc::history_item_add(&history, id, &ui.item_name.peek(), &amount, now());
    let after = calc::history_find(&next, id).and_then(|h| h.items.as_ref()).map_or(0, Vec::len);
    keep(ui, next);
    if after > before {
        ui.item_name.set(String::new());
        ui.item_amount.set(String::new());
        ui.said.set(String::new());
    } else {
        ui.said.set(if calc::number(&amount).is_none() { "The amount is not a number" } else if before >= 50 { "A list takes fifty items" } else { "The total would be too large" }.into());
    }
}

/// A tag typed under a sum: read from its field, which is then emptied.
fn add_tag(ui: Ui, id: i64) {
    spawn(async move {
        let r = js(format!("const e = document.querySelector('[data-tagin=\"{id}\"]'); if (!e) return ''; const v = e.value; e.value = ''; return v;")).await;
        if let Some(text) = r.as_ref().and_then(Value::as_str) {
            if calc::tag(text).is_some() {
                let h = calc::history_tag(&ui.history.peek(), id, text);
                keep(ui, h);
            }
        }
    });
}

/// Every delete asks first; this does the one that was asked about.
fn delete_pending(mut ui: Ui) {
    let p = ui.pending.peek().clone();
    ui.pending.set(None);
    let Some(p) = p else { return };
    let history = ui.history.peek().clone();
    match p.what {
        "sum" => keep(ui, calc::history_remove(&history, p.id)),
        "tag" => keep(ui, calc::history_untag(&history, p.id, &p.tag)),
        "item" => keep(ui, calc::history_item_remove(&history, p.id, p.index, now())),
        "unlist" => keep(ui, calc::history_unlist(&history, p.id)),
        "remind" => {
            keep(ui, calc::history_unremind(&history, p.id));
            ui.reminding.set(None);
        }
        _ => {}
    }
}

/// An answer from the dashboard goes back on the screen, and its sum is the one opened.
fn open_sum(mut ui: Ui, id: i64, value: &str) {
    if ui.current.peek().is_some_and(|c| c != id) {
        close(ui);
    }
    let c = calc::recall(&ui.c.peek(), value);
    ui.c.set(c);
    ui.typed.set(false);
    ui.current.set(Some(id));
    ui.draft.set(None);
    ui.saved.set(false);
    ui.open.set(false);
}

/// A keyboard's key as one of the calculator's, or None.
fn calc_key(name: &str) -> Option<&'static str> {
    const KEYS: [&str; 16] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "+", "-", "*", "/", ".", "="];
    if let Some(k) = KEYS.iter().find(|k| **k == name) {
        return Some(k);
    }
    match name {
        "Enter" => Some("="),
        "Backspace" => Some("del"),
        "Escape" => Some("ac"),
        "%" => Some("pct"),
        "," => Some("."),
        _ => None,
    }
}

// The keys, row by row: [key, what it shows, its kind].
const ROWS: [[(&str, &str, &str); 4]; 5] = [
    [("ac", "AC", "fn"), ("neg", "±", "fn"), ("pct", "%", "fn"), ("/", "÷", "op")],
    [("7", "7", "num"), ("8", "8", "num"), ("9", "9", "num"), ("*", "×", "op")],
    [("4", "4", "num"), ("5", "5", "num"), ("6", "6", "num"), ("-", "−", "op")],
    [("1", "1", "num"), ("2", "2", "num"), ("3", "3", "num"), ("+", "+", "op")],
    [("del", "⌫", "num"), ("0", "0", "num"), (".", ".", "num"), ("=", "=", "op")],
];

// The icons, drawn as SVG in the text's colour.
fn icon_lock(closed: bool) -> Element {
    rsx! {
        svg { width: "24", height: "24", style: "display:block;margin:auto", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round", "aria-hidden": "true",
            rect { x: "5", y: "11", width: "14", height: "10", rx: "2.5" }
            path { d: if closed { "M8 11V7.5a4 4 0 0 1 8 0V11" } else { "M8 11V7.5a4 4 0 0 1 7.6-1.7" } }
            if closed {
                circle { cx: "12", cy: "16", r: "1.2", fill: "currentColor", stroke: "none" }
            }
        }
    }
}
fn icon_copy() -> Element {
    rsx! {
        svg { width: "18", height: "18", style: "display:inline-block;vertical-align:-3px;margin-right:6px", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round", "aria-hidden": "true",
            rect { x: "9", y: "9", width: "11", height: "11", rx: "2" }
            path { d: "M5 15V6a2 2 0 0 1 2-2h9" }
        }
    }
}
fn icon_paste() -> Element {
    rsx! {
        svg { width: "18", height: "18", style: "display:inline-block;vertical-align:-3px;margin-right:6px", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round", "aria-hidden": "true",
            path { d: "M9 5H7a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2h-2" }
            rect { x: "9", y: "3", width: "6", height: "4", rx: "1" }
        }
    }
}
fn icon_lens() -> Element {
    rsx! {
        svg { width: "22", height: "22", style: "display:block;margin:auto", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round", "aria-hidden": "true",
            circle { cx: "10.5", cy: "10.5", r: "6.5" }
            path { d: "M15.5 15.5L21 21" }
        }
    }
}
fn icon_tag() -> Element {
    rsx! {
        svg { width: "16", height: "16", style: "display:block;flex:none", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round", "aria-hidden": "true",
            path { d: "M3 4.5V11a2 2 0 0 0 .6 1.4l8 8a2 2 0 0 0 2.8 0l6-6a2 2 0 0 0 0-2.8l-8-8A2 2 0 0 0 11 3H4.500A1.500 1.500 0 0 0 3 4.500z" }
            circle { cx: "7.500", cy: "7.500", r: "1.200", fill: "currentColor", stroke: "none" }
        }
    }
}
fn icon_x() -> Element {
    rsx! {
        svg { width: "12", height: "12", style: "display:block", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "3", stroke_linecap: "round", "aria-hidden": "true",
            path { d: "M6 6l12 12M18 6L6 18" }
        }
    }
}
fn icon_list() -> Element {
    rsx! {
        svg { width: "22", height: "22", style: "display:block;margin:auto", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round", "aria-hidden": "true",
            path { d: "M9 6h11M9 12h11M9 18h11" }
            circle { cx: "4.5", cy: "6", r: "1.1", fill: "currentColor" }
            circle { cx: "4.5", cy: "12", r: "1.1", fill: "currentColor" }
            circle { cx: "4.5", cy: "18", r: "1.1", fill: "currentColor" }
        }
    }
}
fn icon_bell(size: u32) -> Element {
    rsx! {
        svg { width: "{size}", height: "{size}", style: "display:block;margin:auto;flex:none", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round", "aria-hidden": "true",
            path { d: "M6 16.5V11a6 6 0 0 1 12 0v5.5l1.500 2H4.500z" }
            path { d: "M10 21a2.200 2.200 0 0 0 4 0" }
        }
    }
}
fn icon_bin() -> Element {
    rsx! {
        svg { width: "24", height: "24", style: "display:block;margin:auto", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round", "aria-hidden": "true",
            path { d: "M4 7h16M10 11v6M14 11v6M6 7l1 12a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2l1-12M9 7V5a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2" }
        }
    }
}
fn icon_delete() -> Element {
    rsx! {
        svg { width: "32", height: "32", style: "display:block;margin:auto", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round", "aria-hidden": "true",
            path { d: "M9 5h10.5A1.5 1.5 0 0 1 21 6.5v11a1.5 1.5 0 0 1-1.5 1.5H9l-6-7z" }
            path { d: "M12 9.5l5 5M17 9.5l-5 5" }
        }
    }
}

fn ask_delete(mut ui: Ui) -> Element {
    let Some(p) = ui.pending.read().clone() else { return rsx! {} };
    let yes = if matches!(p.what, "unlist" | "tag" | "remind") { "Remove" } else { "Delete" };
    rsx! {
        div { class: "ask", "data-pending": "", role: "alertdialog", "aria-label": "Delete?",
            p { "{p.text}" }
            button { class: "link", r#type: "button", "data-pending-no": "", onclick: move |_| ui.pending.set(None), "Cancel" }
            button { class: "link danger", r#type: "button", "data-pending-yes": "", onclick: move |_| delete_pending(ui), "{yes}" }
        }
    }
}

/// The page starts: what was saved is read back, and the phone's zone.
async fn start(mut ui: Ui) {
    native::init();
    let read = "let z = null; try { z = Intl.DateTimeFormat().resolvedOptions().timeZone; } catch (e) {} \
                return [localStorage.getItem('calculator.history'), localStorage.getItem('calculator.notes'), z, new Date().getTimezoneOffset()];";
    if let Some(Value::Array(a)) = js(read.into()).await {
        let parsed = |v: Option<&Value>| v.and_then(Value::as_str).and_then(|s| serde_json::from_str::<Value>(s).ok());
        if let Some(saved) = parsed(a.first()) {
            ui.history.set(calc::history_clean(&saved));
        }
        if let Some(notes) = parsed(a.get(1)) {
            ui.memos.set(calc::memos_clean(&notes));
        }
        let offset = a.get(3).and_then(Value::as_f64).unwrap_or(0.0) as i64;
        let zone = match a.get(2).and_then(Value::as_str) {
            Some(z) if calc::valid_zone(z) => z.to_string(),
            _ => calc::zone_offset(-offset),
        };
        ui.zone.set(zone);
    }
    // a cycle's notifications past the ten the phone was given
    let cycles: Vec<i64> = ui.history.peek().iter().filter(|h| h.repeat.is_some()).map(|h| h.id).collect();
    for id in cycles {
        ahead(ui, id).await;
    }
    run_js("const e = document.querySelector('.calc'); e && e.focus();".into());
    // `--eval <js>` on the command line runs a script in the page, as Quillo's shell does:
    // the way a test drives the app.
    let args: Vec<String> = std::env::args().collect();
    for (i, a) in args.iter().enumerate() {
        if a == "--eval" {
            if let Some(code) = args.get(i + 1) {
                run_js(code.clone());
            }
        }
    }
}

#[allow(non_snake_case)]
fn Calculator() -> Element {
    let mut ui = Ui {
        c: use_signal(calc::start),
        history: use_signal(Vec::new),
        open: use_signal(|| false),
        lit: use_signal(String::new),
        glow: use_signal(|| "glow-a"),
        current: use_signal(|| None),
        draft: use_signal(|| None),
        saved: use_signal(|| false),
        typed: use_signal(|| false),
        asking: use_signal(|| false),
        menu: use_signal(|| false),
        said: use_signal(String::new),
        pending: use_signal(|| None),
        closing: use_signal(|| false),
        picked: use_signal(|| None),
        listing: use_signal(|| None),
        item_name: use_signal(String::new),
        item_amount: use_signal(String::new),
        looking: use_signal(|| None),
        reminding: use_signal(|| None),
        remind_text: use_signal(String::new),
        remind_said: use_signal(String::new),
        remind_every: use_signal(String::new),
        remind_until: use_signal(String::new),
        zone: use_signal(|| "UTC".to_string()),
        cal: use_signal(String::new),
        cal_day: use_signal(String::new),
        memos: use_signal(Vec::new),
    };
    use_hook(|| {
        spawn(start(ui));
    });

    let c = ui.c.read().clone();
    let history = ui.history.read().clone();
    let open = *ui.open.read();
    let lit = ui.lit.read().clone();
    let glow = *ui.glow.read();
    let current = *ui.current.read();
    let draft = ui.draft.read().clone();
    let saved = *ui.saved.read();
    let typed = *ui.typed.read();
    let asking = *ui.asking.read();
    let menu = *ui.menu.read();
    let said = ui.said.read().clone();
    let closing = *ui.closing.read();
    let picked = ui.picked.read().clone();
    let listing = *ui.listing.read();
    let item_name = ui.item_name.read().clone();
    let item_amount = ui.item_amount.read().clone();
    let looking = *ui.looking.read();
    let reminding = *ui.reminding.read();
    let remind_text = ui.remind_text.read().clone();
    let remind_said = ui.remind_said.read().clone();
    let remind_every = ui.remind_every.read().clone();
    let remind_until = ui.remind_until.read().clone();
    let zone = ui.zone.read().clone();
    let cal = ui.cal.read().clone();
    let cal_day = ui.cal_day.read().clone();
    let memos = ui.memos.read().clone();
    let t = now();
    let tz = calc::zone(&zone);

    let opened = current.and_then(|id| calc::history_find(&history, id).cloned());
    let plain = if typed { calc::plain(&c) } else { None };
    let ready: Option<Done> = if current.is_some() { draft.clone().or(plain) } else if c.done.is_none() { plain } else { None };
    let due = calc::due(&history, t);

    // The calendar: the reminders of the days shown, and each day's total.
    let today = calc::day_of(t, &tz);
    let cday = calc::cal_day(&cal_day).unwrap_or_else(|| today.clone());
    let in_cal = open && !cal.is_empty() && listing.is_none() && looking.is_none();
    let agenda = if in_cal {
        let (a, b) = calc::cal_span(&cal, &cday);
        calc::agenda(&history, calc::day_start(&a, &tz), calc::day_start(&b, &tz), &tz)
    } else {
        vec![]
    };
    let cdays = calc::agenda_days(&agenda);
    let on_day = |d: &str| cdays.iter().find(|x| x.day == d).cloned();
    let ctotal = calc::agenda_total(&agenda, if cal == "month" { &cday[0..7] } else { "" }); // a month's total leaves out the days beside it
    let memo_key = if cal.is_empty() { None } else { calc::memo_key(&cal, &cday) };
    let here = match cal.as_str() {
        "month" => cday[0..7] == today[0..7],
        "week" => calc::week_start(&cday) == calc::week_start(&today),
        _ => cday == today,
    };
    let seen = looking.and_then(|id| calc::history_find(&history, id).cloned());
    let list = listing.and_then(|id| calc::history_find(&history, id).cloned());
    let tags = calc::tags(&history);
    // a tag no sum has is no filter
    let only: Option<String> = picked.filter(|p| !calc::history_with(&history, Some(p)).is_empty());
    let listed = calc::history_with(&history, only.as_deref());
    let free = calc::history_free(&history, only.as_deref());
    let shown = calc::show(&c.entry);
    let size = match shown.chars().count() {
        n if n > 13 => "xs",
        n if n > 10 => "s",
        n if n > 7 => "m",
        _ => "",
    };
    let cycle = |h: &Sum| match &h.repeat {
        None => String::new(),
        Some(r) => format!(" · every {}{}", r.every, r.until.map(|u| format!(" until {}", day_text(u, &zone))).unwrap_or_default()),
    };

    // The bar above the screen.
    let save_text = match &opened {
        Some(o) if o.items.is_some() => if saved { "Added" } else { "Add to list" },
        _ => if saved { "Saved" } else { "Save" },
    };
    let has_ready = ready.is_some();
    let closing_ask = match (&opened, &ready) {
        (Some(o), Some(r)) if closing => {
            let is_list = o.items.is_some();
            let to = if o.name.is_empty() { if is_list { "this list" } else { "this sum" }.to_string() } else { o.name.clone() };
            let text = format!("{} {} to {}?", if is_list { "Add" } else { "Save" }, r.result, to);
            let r = r.clone();
            rsx! {
                div { class: "ask", "data-closing": "", role: "alertdialog", "aria-label": "This answer is not saved",
                    p { "{text}" }
                    button { class: "link", r#type: "button", "data-closing-cancel": "", onclick: move |_| ui.closing.set(false), "Cancel" }
                    button { class: "link", r#type: "button", "data-closing-new": "", onclick: move |_| close_with(ui, Some(r.clone())), "Keep as new" }
                    button { class: "link strong", r#type: "button", "data-closing-save": "",
                        onclick: move |_| {
                            save(ui);
                            close(ui);
                        },
                        if is_list { "Add" } else { "Save" }
                    }
                }
            }
        }
        _ => rsx! {},
    };

    // A sum's own history.
    let versions_view = match (&seen, &list) {
        (Some(s), None) if open => {
            let s = s.clone();
            let sid = s.id;
            let rows = calc::versions(&s).into_iter().enumerate().map(|(i, v)| {
                let value = v.value.clone();
                rsx! {
                    li { key: "{i}",
                        button { class: "sumrow version", r#type: "button", "data-version": "{v.value}",
                            onclick: move |_| {
                                open_sum(ui, sid, &value);
                                ui.looking.set(None);
                            },
                            span { class: "when", "data-when": "",
                                {when(v.at, &zone)}
                                if i == 0 {
                                    span { class: "now", "  ·  now" }
                                }
                            }
                            span { "{v.expr}" }
                            b { "{v.result}" }
                        }
                    }
                }
            });
            rsx! {
                section { class: "past", "data-versions": "", "aria-label": "History of this sum",
                    header {
                        button { class: "link", r#type: "button", "data-back": "", onclick: move |_| ui.looking.set(None), "Back" }
                        h2 { class: if s.name.is_empty() { "title unnamed" } else { "title" }, if s.name.is_empty() { "History of this sum" } else { "{s.name}" } }
                        button { class: "link", r#type: "button",
                            onclick: move |_| {
                                ui.open.set(false);
                                ui.looking.set(None);
                            },
                            "Done"
                        }
                    }
                    ol { {rows} }
                }
            }
        }
        _ => rsx! {},
    };

    // A list's items.
    let list_view = match &list {
        Some(l) if open => {
            let l = l.clone();
            let lid = l.id;
            let body = match &l.items {
                None => rsx! {
                    div { class: "make",
                        p { "A list holds items with a name each, such as food, laundry or fare. Its answer is their total. What this sum holds now ({l.result}) becomes the first item." }
                        button { class: "chip", r#type: "button", "data-make-list": "",
                            onclick: move |_| {
                                let h = calc::history_list(&ui.history.peek(), lid, now());
                                keep(ui, h);
                            },
                            "Make it a list"
                        }
                    }
                },
                Some(items) => {
                    let n = items.len();
                    let rows = items.iter().enumerate().map(|(i, it)| {
                        let ask = format!("Delete {} ({})?", if it.name.is_empty() { "this item" } else { &it.name }, calc::show(&it.value));
                        rsx! {
                            li { key: "{i}",
                                div { class: "item",
                                    input { class: "name", "data-item-name": "{i}", value: "{it.name}", placeholder: "Name", maxlength: "40", "enterkeyhint": "done", autocomplete: "off", "aria-label": "Name of this item",
                                        oninput: move |e: FormEvent| {
                                            let h = calc::history_item_rename(&ui.history.peek(), lid, i, &e.value());
                                            keep(ui, h);
                                        },
                                        onkeydown: move |e: KeyboardEvent| {
                                            if e.key() == Key::Enter {
                                                blur();
                                            }
                                        },
                                    }
                                    b { "data-item-value": "{i}", {calc::show(&it.value)} }
                                    button { class: "lens", r#type: "button", "data-item-remove": "{i}", "aria-label": "Remove this item",
                                        onclick: move |_| {
                                            ui.pending.set(Some(Pending { what: "item", id: lid, tag: String::new(), index: i, text: ask.clone() }));
                                            ui.said.set(String::new());
                                        },
                                        {icon_bin()}
                                    }
                                }
                            }
                        }
                    });
                    let value = l.value.clone();
                    let unlist_text = if n == 1 { "Remove its 1 item? The total stays.".to_string() } else { format!("Remove its {n} items? The total stays.") };
                    rsx! {
                        ol { {rows} }
                        div { class: "adder",
                            input { class: "name", "data-new-name": "", value: "{item_name}", placeholder: "food, laundry, fare…", maxlength: "40", "enterkeyhint": "next", autocomplete: "off", "aria-label": "Name of a new item",
                                oninput: move |e: FormEvent| ui.item_name.set(e.value()),
                            }
                            input { class: "amount", "data-new-amount": "", value: "{item_amount}", placeholder: "0", "inputmode": "decimal", maxlength: "20", "enterkeyhint": "done", autocomplete: "off", "aria-label": "Amount of the new item",
                                oninput: move |e: FormEvent| ui.item_amount.set(e.value()),
                                onkeydown: move |e: KeyboardEvent| {
                                    if e.key() == Key::Enter {
                                        add_item(ui);
                                    }
                                },
                            }
                            button { class: "link strong", r#type: "button", "data-new-add": "", disabled: item_amount.trim().is_empty(), onclick: move |_| add_item(ui), "Add" }
                        }
                        if !said.is_empty() {
                            span { class: "said", "data-list-said": "", role: "status", "{said}" }
                        }
                        button { class: "total", r#type: "button", "data-total": "",
                            onclick: move |_| {
                                open_sum(ui, lid, &value);
                                ui.listing.set(None);
                            },
                            span { "{l.expr} · total" }
                            b { "{l.result}" }
                        }
                        div { class: "foot",
                            button { class: "link", r#type: "button", "data-unlist": "",
                                onclick: move |_| ui.pending.set(Some(Pending { what: "unlist", id: lid, tag: String::new(), index: 0, text: unlist_text.clone() })),
                                "Make it a plain sum"
                            }
                        }
                    }
                }
            };
            rsx! {
                section { class: "past", "data-list-view": "", "aria-label": "The items of this list",
                    header {
                        button { class: "link", r#type: "button", "data-back": "",
                            onclick: move |_| {
                                ui.listing.set(None);
                                ui.pending.set(None);
                            },
                            "Back"
                        }
                        h2 { class: if l.name.is_empty() { "title unnamed" } else { "title" }, if l.name.is_empty() { "List" } else { "{l.name}" } }
                        button { class: "link", r#type: "button",
                            onclick: move |_| {
                                ui.open.set(false);
                                ui.listing.set(None);
                            },
                            "Done"
                        }
                    }
                    {ask_delete(ui)}
                    {body}
                }
            }
        }
        _ => rsx! {},
    };

    // The dashboard: the sums, or the calendar.
    let dashboard = if open && list.is_none() && seen.is_none() {
        let views = [("", "Sums"), ("day", "Day"), ("week", "Week"), ("month", "Month")].into_iter().map(|(v, name)| {
            let on = cal == v;
            let day = cal_day.clone();
            rsx! {
                button { key: "{name}", r#type: "button", class: if on { "pick on" } else { "pick" }, "data-view": if v.is_empty() { "sums" } else { v }, "aria-pressed": if on { "true" } else { "false" },
                    onclick: move |_| show_cal(ui, v, day.clone()),
                    "{name}"
                }
            }
        });
        let calnav = if cal.is_empty() {
            rsx! {}
        } else {
            let (prev, next) = (calc::cal_move(&cal, &cday, -1), calc::cal_move(&cal, &cday, 1));
            rsx! {
                div { class: "calnav",
                    button { class: "link step", r#type: "button", "data-cal-prev": "", "aria-label": "The {cal} before", onclick: move |_| ui.cal_day.set(prev.clone()), "‹" }
                    h3 { "data-cal-title": "", {calc::cal_title(&cal, &cday)} }
                    button { class: "link", r#type: "button", "data-cal-today": "", disabled: here, onclick: move |_| ui.cal_day.set(String::new()), "Today" }
                    button { class: "link step", r#type: "button", "data-cal-next": "", "aria-label": "The {cal} after", onclick: move |_| ui.cal_day.set(next.clone()), "›" }
                }
            }
        };
        let month_view = if cal != "month" {
            rsx! {}
        } else {
            let heads = (0..7).map(|i| rsx! {
                span { class: "dow", key: "{i}", {&calc::DAYS[(i + 6) % 7][0..1]} }
            });
            let cells = calc::month(&cday).into_iter().flatten().map(|d| {
                let od = on_day(&d);
                let mut class = String::from("cell");
                if d[0..7] != cday[0..7] {
                    class.push_str(" out");
                }
                if d == today {
                    class.push_str(" today");
                }
                let aria = match &od {
                    None => calc::cal_title("day", &d),
                    Some(o) => format!("{}: {}, total {}", calc::cal_title("day", &d), reminders(o.count), calc::show(&o.total)),
                };
                let noted = !calc::memo_of(&memos, &d).is_empty();
                let to = d.clone();
                rsx! {
                    button { key: "{d}", r#type: "button", "data-day": "{d}", class: "{class}", "aria-label": "{aria}",
                        onclick: move |_| show_cal(ui, "day", to.clone()),
                        span { class: "num", {calc::day_number(&d).to_string()} }
                        if noted {
                            span { class: "dot", "data-day-noted": "{d}", "aria-label": "Has a note" }
                        }
                        if let Some(o) = &od {
                            span { class: "amt", "data-day-total": "{d}", {calc::short(&o.total)} }
                        }
                    }
                }
            });
            rsx! {
                div { class: "month", "data-month": "",
                    {heads}
                    {cells}
                }
            }
        };
        let week_view = if cal != "week" {
            rsx! {}
        } else {
            let rows = calc::week(&cday).into_iter().map(|d| {
                let od = on_day(&d);
                let memo = calc::memo_of(&memos, &d);
                let dname = format!("{} {}", calc::DAYS[calc::weekday(&d) as usize - 1], calc::day_number(&d));
                let note = format!("{}{}{}", od.as_ref().map(|o| reminders(o.count)).unwrap_or_default(), if od.is_some() && !memo.is_empty() { " · " } else { "" }, memo);
                let total = od.as_ref().map(|o| calc::show(&o.total)).unwrap_or_default();
                let to = d.clone();
                rsx! {
                    li { key: "{d}",
                        button { r#type: "button", class: if d == today { "dayrow today" } else { "dayrow" }, "data-day": "{d}",
                            onclick: move |_| show_cal(ui, "day", to.clone()),
                            span { class: "dname", "{dname}" }
                            span { class: "dcount", "data-day-note": "{d}", "{note}" }
                            b { "data-day-total": "{d}", "{total}" }
                        }
                    }
                }
            });
            rsx! {
                ol { "data-week": "", {rows} }
            }
        };
        let day_view = if cal != "day" {
            rsx! {}
        } else if agenda.is_empty() {
            rsx! {
                p { class: "none", "data-cal-none": "", "No reminders this day." }
            }
        } else {
            let rows = agenda.iter().filter_map(|e| {
                let h = calc::history_find(&history, e.id)?.clone();
                let is_due = e.at <= t;
                let time = clock(e.at, &zone);
                let text = format!("{}{}{}", if is_due { "Due · " } else { "" }, label(&h), h.repeat.as_ref().map(|r| format!(" · every {}", r.every)).unwrap_or_default());
                let aria = format!("{}: {}. Open its reminder", time, label(&h));
                let day = cal_day.clone();
                Some(rsx! {
                    li { key: "{e.id}.{e.at}",
                        button { class: "dayrow", r#type: "button", "data-entry": "{e.id}", "aria-label": "{aria}",
                            onclick: move |_| {
                                show_cal(ui, "", day.clone());
                                ui.picked.set(None);
                                open_remind(ui, &h);
                            },
                            span { class: "dname", "{time}" }
                            span { class: if is_due { "dcount due" } else { "dcount" }, "{text}" }
                            b { {calc::show(&e.value)} }
                        }
                    }
                })
            });
            rsx! {
                ol { "data-day-list": "", {rows} }
            }
        };
        let memo_view = match &memo_key {
            None => rsx! {},
            Some(key) => {
                let k = key.clone();
                let text = calc::memo_of(&memos, key);
                let title = calc::cal_title(&cal, &cday);
                rsx! {
                    textarea { class: "memo", key: "{key}", "data-memo": "{key}", rows: "2", maxlength: "500", value: "{text}", placeholder: "A note for this {cal}", "aria-label": "A note for {title}", autocomplete: "off",
                        oninput: move |e: FormEvent| {
                            let next = calc::memo_set(&ui.memos.peek(), &k, &e.value());
                            store("calculator.notes", serde_json::to_string(&next).unwrap_or_default());
                            ui.memos.set(next);
                        },
                    }
                    div { class: "caltotal", "data-cal-total": "",
                        span { {reminders(ctotal.0)} " · total" }
                        b { {calc::show(&ctotal.1)} }
                    }
                }
            }
        };
        let ask_clear = if !asking {
            rsx! {}
        } else {
            let text = format!(
                "{}{}{}",
                if free == 1 { "Clear 1 sum".to_string() } else { format!("Clear {free} sums") },
                match &only {
                    None => "?".to_string(),
                    Some(o) => format!(" tagged {o}?"),
                },
                if free < listed.len() { " Locked sums stay." } else { "" }
            );
            let only = only.clone();
            rsx! {
                div { class: "ask", "data-ask": "", role: "alertdialog", "aria-label": "Clear the dashboard?",
                    p { "{text}" }
                    button { class: "link", r#type: "button", "data-ask-no": "", onclick: move |_| ui.asking.set(false), "Cancel" }
                    button { class: "link danger", r#type: "button", "data-ask-yes": "",
                        onclick: move |_| {
                            let h = calc::history_clear(&ui.history.peek(), only.as_deref());
                            keep(ui, h);
                            ui.asking.set(false);
                            ui.pending.set(None);
                        },
                        "Clear"
                    }
                }
            }
        };
        let strip = if !cal.is_empty() || tags.is_empty() {
            rsx! {}
        } else {
            let picks = tags.iter().map(|tag| {
                let on = only.as_ref().is_some_and(|o| o.to_lowercase() == tag.to_lowercase());
                let tag = tag.clone();
                let to = tag.clone();
                rsx! {
                    button { key: "{tag}", r#type: "button", class: if on { "pick on" } else { "pick" }, "data-pick": "{tag}",
                        onclick: move |_| {
                            ui.picked.set(if on { None } else { Some(to.clone()) });
                            ui.asking.set(false);
                            ui.pending.set(None);
                        },
                        "{tag}"
                    }
                }
            });
            rsx! {
                div { class: "strip", "data-strip": "", role: "group", "aria-label": "Show one tag",
                    button { r#type: "button", class: if only.is_none() { "pick on" } else { "pick" }, "data-pick": "",
                        onclick: move |_| {
                            ui.picked.set(None);
                            ui.asking.set(false);
                            ui.pending.set(None);
                        },
                        "All"
                    }
                    {picks}
                }
            }
        };
        let sums = if !cal.is_empty() {
            rsx! {}
        } else if history.is_empty() {
            rsx! {
                p { class: "none", "No sums yet." }
            }
        } else {
            let rows = listed.iter().map(|h| {
                let id = h.id;
                let locked = h.locked;
                let value = h.value.clone();
                let is_due = calc::is_due(h, t);
                let h_label = label(h);
                let tag_pills = h.tags.iter().map(|tag| {
                    let tag = tag.clone();
                    let (pick, off) = (tag.clone(), tag.clone());
                    let ask = format!("Remove the tag {} from {}?", tag, h_label);
                    rsx! {
                        span { class: "tag", key: "{tag}",
                            button { class: "tagname", r#type: "button", "data-tag": "{tag}", "aria-label": "Show sums tagged {tag}",
                                onclick: move |_| {
                                    ui.picked.set(Some(pick.clone()));
                                    ui.asking.set(false);
                                    ui.pending.set(None);
                                },
                                "{tag}"
                            }
                            button { class: "tagoff", r#type: "button", "data-untag": "{tag}", "aria-label": "Remove the tag {tag}",
                                onclick: move |_| {
                                    ui.pending.set(Some(Pending { what: "tag", id, tag: off.clone(), index: 0, text: ask.clone() }));
                                    ui.asking.set(false);
                                },
                                {icon_x()}
                            }
                        }
                    }
                });
                let bell_class = format!("lens{}{}", if h.remind.is_some() { " on" } else { "" }, if is_due { " due" } else { "" });
                let bell_aria = match h.remind {
                    None => "Set a reminder for this sum".to_string(),
                    Some(r) => format!("Reminder: {}", when(r, &zone)),
                };
                let (hb, ho, hs) = (h.clone(), h.clone(), h.clone());
                let remind_row = if reminding == Some(id) {
                    let off_text = h.remind.map(|r| format!("Remove the reminder ({}) from {}?", when(r, &zone), h_label));
                    let min_day = remind_text.get(0..10).unwrap_or("").to_string();
                    rsx! {
                        div { class: "remind", "data-remind": "{id}",
                            input { class: "whenin", r#type: "datetime-local", "data-remind-in": "", value: "{remind_text}", min: local(t, &zone), "aria-label": "When to be reminded of this sum",
                                oninput: move |e: FormEvent| ui.remind_text.set(e.value()),
                            }
                            select { class: "whenin every", "data-remind-every": "", "aria-label": "Repeat",
                                onchange: move |e: FormEvent| ui.remind_every.set(calc::every(&e.value()).unwrap_or("").to_string()),
                                for (v, name) in [("once", "Once"), ("day", "Every day"), ("week", "Every week"), ("month", "Every month"), ("year", "Every year")] {
                                    option { key: "{v}", value: "{v}", selected: remind_every == v || (v == "once" && remind_every.is_empty()), "{name}" }
                                }
                            }
                            if !remind_every.is_empty() {
                                label { class: "until",
                                    "until"
                                    input { class: "whenin", r#type: "date", "data-remind-until": "", value: "{remind_until}", min: "{min_day}", "aria-label": "The last day of the cycle, or none",
                                        oninput: move |e: FormEvent| ui.remind_until.set(e.value()),
                                    }
                                }
                            }
                            button { class: "link strong", r#type: "button", "data-remind-set": "", disabled: remind_text.is_empty(), onclick: move |_| set_remind(ui, id), "Set" }
                            if let Some(text) = off_text {
                                button { class: "link", r#type: "button", "data-remind-off": "",
                                    onclick: move |_| {
                                        ui.pending.set(Some(Pending { what: "remind", id, tag: String::new(), index: 0, text: text.clone() }));
                                        ui.asking.set(false);
                                    },
                                    "Remove"
                                }
                            }
                            if !remind_said.is_empty() {
                                span { class: "said", "data-remind-said": "", role: "status", "{remind_said}" }
                            }
                        }
                    }
                } else if let Some(r) = h.remind {
                    let text = format!("{}{}{}", if is_due { "Due · " } else { "" }, when(r, &zone), cycle(h));
                    let zone = zone.clone();
                    rsx! {
                        div { class: if is_due { "remind due" } else { "remind" }, "data-remind": "{id}",
                            button { class: "set", r#type: "button", "data-remind-open": "{id}", onclick: move |_| open_remind(ui, &hs),
                                {icon_bell(16)}
                                "{text}"
                            }
                            if h.repeat.is_some() && is_due {
                                button { class: "link strong", r#type: "button", "data-remind-done": "{id}", "aria-label": "Done: move this reminder to its next time",
                                    onclick: move |_| {
                                        let next = calc::history_remind_done(&ui.history.peek(), id, now(), &calc::zone(&zone));
                                        keep(ui, next);
                                        spawn(async move {
                                            ahead(ui, id).await;
                                        });
                                    },
                                    "Done"
                                }
                            }
                        }
                    }
                } else {
                    rsx! {}
                };
                let delete_text = format!("Delete {}?", h_label);
                let _ = &ho;
                rsx! {
                    li { key: "{id}",
                        div { class: "slide", "data-slide": "{id}",
                            div { class: "row",
                                button { r#type: "button", class: if locked { "lock on" } else { "lock" }, "data-lock": "{id}", "aria-pressed": if locked { "true" } else { "false" },
                                    "aria-label": if locked { "Locked: stays when the dashboard is cleared" } else { "Lock" },
                                    onclick: move |_| {
                                        let next = calc::history_lock(&ui.history.peek(), id, !locked);
                                        keep(ui, next);
                                    },
                                    {icon_lock(locked)}
                                }
                                input { class: "name", "data-name": "{id}", value: "{h.name}", placeholder: "Name", maxlength: "40", "enterkeyhint": "done", autocomplete: "off", "aria-label": "Name of this sum",
                                    oninput: move |e: FormEvent| {
                                        let next = calc::history_rename(&ui.history.peek(), id, &e.value());
                                        keep(ui, next);
                                    },
                                    onkeydown: move |e: KeyboardEvent| {
                                        if e.key() == Key::Enter {
                                            blur();
                                        }
                                    },
                                }
                                button { class: "sumrow", r#type: "button", "data-value": "{h.value}",
                                    onclick: move |_| {
                                        ui.asking.set(false);
                                        ui.pending.set(None);
                                        open_sum(ui, id, &value);
                                    },
                                    span { "{h.expr}" }
                                    b { "{h.result}" }
                                }
                                div { class: "tags", "data-tags": "{id}",
                                    {icon_tag()}
                                    {tag_pills}
                                    if h.tags.len() < 5 {
                                        input { class: "tagin", "data-tagin": "{id}", placeholder: "Add tag", maxlength: "20", "enterkeyhint": "done", autocomplete: "off", "autocapitalize": "none", "aria-label": "Add a tag to this sum",
                                            onkeydown: move |e: KeyboardEvent| {
                                                if e.key() == Key::Enter {
                                                    add_tag(ui, id);
                                                }
                                            },
                                            onblur: move |_| add_tag(ui, id),
                                        }
                                    }
                                    span { class: "tools",
                                        button { r#type: "button", class: "{bell_class}", "data-bell": "{id}", "aria-label": "{bell_aria}",
                                            onclick: move |_| {
                                                if *ui.reminding.peek() == Some(id) {
                                                    ui.reminding.set(None);
                                                } else {
                                                    open_remind(ui, &hb);
                                                }
                                            },
                                            {icon_bell(22)}
                                        }
                                        button { r#type: "button", class: if h.items.is_some() { "lens on" } else { "lens" }, "data-list": "{id}", "aria-label": if h.items.is_some() { "This list's items" } else { "Make this sum a list" },
                                            onclick: move |_| {
                                                ui.listing.set(Some(id));
                                                ui.item_name.set(String::new());
                                                ui.item_amount.set(String::new());
                                                ui.said.set(String::new());
                                                ui.asking.set(false);
                                                ui.pending.set(None);
                                            },
                                            {icon_list()}
                                        }
                                        button { class: "lens", r#type: "button", "data-lens": "{id}", "aria-label": "This sum's history, with dates",
                                            onclick: move |_| {
                                                ui.looking.set(Some(id));
                                                ui.asking.set(false);
                                                ui.pending.set(None);
                                            },
                                            {icon_lens()}
                                        }
                                    }
                                }
                                {remind_row}
                            }
                            if !locked {
                                button { class: "del", r#type: "button", "data-delete": "{id}", "aria-label": "Delete this sum",
                                    onclick: move |_| {
                                        ui.pending.set(Some(Pending { what: "sum", id, tag: String::new(), index: 0, text: delete_text.clone() }));
                                        ui.asking.set(false);
                                    },
                                    {icon_bin()}
                                }
                            }
                        }
                    }
                }
            });
            rsx! {
                ol { {rows} }
            }
        };
        rsx! {
            section { class: "past", "data-past": "", "aria-label": "Dashboard",
                header {
                    button { class: "link", r#type: "button", "data-clear": "", disabled: free == 0 || asking || !cal.is_empty(),
                        onclick: move |_| {
                            ui.asking.set(true);
                            ui.pending.set(None);
                        },
                        "Clear"
                    }
                    h2 { "Dashboard" }
                    button { class: "link", r#type: "button", "data-done": "",
                        onclick: move |_| {
                            ui.open.set(false);
                            ui.asking.set(false);
                            ui.pending.set(None);
                        },
                        "Done"
                    }
                }
                div { class: "strip", "data-views": "", role: "group", "aria-label": "Show the sums, or the reminders by day, week or month", {views} }
                {calnav}
                {month_view}
                {week_view}
                {day_view}
                {memo_view}
                {ask_clear}
                {ask_delete(ui)}
                {strip}
                {sums}
            }
        }
    } else {
        rsx! {}
    };

    let keys = ROWS.iter().flatten().map(|(k, text, kind)| {
        let k = *k;
        let class = format!("key {}{}{}", kind, if c.op.as_deref() == Some(k) && c.fresh { " on" } else { "" }, if lit == k { format!(" {glow}") } else { String::new() });
        rsx! {
            button { key: "{k}", r#type: "button", "data-key": "{k}", "aria-label": "{k}", class: "{class}", onclick: move |_| press(ui, k),
                if k == "ac" {
                    {calc::clear_label(&c)}
                } else if k == "del" {
                    {icon_delete()}
                } else {
                    "{text}"
                }
            }
        }
    });

    rsx! {
        div { class: "calc", tabindex: "0", autofocus: true,
            onkeydown: move |e: KeyboardEvent| {
                let name = match e.key() {
                    Key::Character(s) => s,
                    Key::Enter => "Enter".to_string(),
                    Key::Backspace => "Backspace".to_string(),
                    Key::Escape => "Escape".to_string(),
                    _ => String::new(),
                };
                let chord = e.modifiers().meta() || e.modifiers().ctrl();
                if *ui.open.peek() {
                    if name == "Escape" {
                        e.prevent_default();
                        ui.open.set(false);
                    }
                } else if chord {
                    if name == "c" {
                        e.prevent_default();
                        copy(ui);
                    } else if name == "v" {
                        e.prevent_default();
                        paste(ui);
                    }
                } else if let Some(k) = calc_key(&name) {
                    e.prevent_default();
                    press(ui, k);
                }
            },
            div { class: "bar",
                button { class: "link", r#type: "button", "data-history": "",
                    onclick: move |_| {
                        ui.open.set(true);
                        ui.asking.set(false);
                        ui.pending.set(None);
                        ui.looking.set(None);
                        ui.listing.set(None);
                        ui.reminding.set(None);
                        ui.cal_day.set(String::new());
                    },
                    "Dashboard"
                    if due > 0 {
                        span { class: "count", "data-due": "", "aria-label": if due == 1 { "1 reminder is due".to_string() } else { format!("{due} reminders are due") }, "{due}" }
                    }
                }
                match &opened {
                    Some(o) => rsx! {
                        div { class: if o.name.is_empty() { "title unnamed" } else { "title" }, "data-title": "", if o.name.is_empty() { "{o.expr}" } else { "{o.name}" } }
                    },
                    None => rsx! {
                        div { class: "title" }
                    },
                }
                button { class: "link", r#type: "button", "data-save": "", disabled: !has_ready, onclick: move |_| save(ui), "{save_text}" }
                if opened.is_some() {
                    button { class: "link", r#type: "button", "data-close": "", "aria-label": "Close this sum",
                        onclick: move |_| {
                            if ready_of(ui).is_none() {
                                close(ui);
                            } else {
                                ui.closing.set(true);
                            }
                        },
                        "Close"
                    }
                }
            }
            {closing_ask}
            div { class: "sum", "data-sum": "", {calc::expr(&c.expr)} }
            div { class: "clip",
                if menu {
                    button { class: "chip", r#type: "button", "data-copy": "", onclick: move |_| copy(ui),
                        {icon_copy()}
                        "Copy"
                    }
                    button { class: "chip", r#type: "button", "data-paste": "", onclick: move |_| paste(ui),
                        {icon_paste()}
                        "Paste"
                    }
                }
                if !menu && !said.is_empty() {
                    span { class: "said", "data-said": "", role: "status", "{said}" }
                }
            }
            div { class: "screen {size}", "data-screen": "", "aria-live": "polite", role: "button", "aria-label": "{shown}: copy or paste",
                onclick: move |_| {
                    let m = *ui.menu.peek();
                    ui.menu.set(!m);
                    ui.said.set(String::new());
                },
                "{shown}"
            }
            div { class: "keys", {keys} }
            {versions_view}
            {list_view}
            {dashboard}
        }
    }
}
