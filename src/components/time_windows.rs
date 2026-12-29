//! The *Schedule* step's editor of an alarm's time constraints (Aodh's evaluation windows): one
//! card per window with its name, time zone and either day chips with a start and an end time,
//! or, with *Custom cron* on, a raw cron start and a duration. A summary line says what the
//! window means and the exact start and duration Aodh gets. The value is a JSON list of
//! [`WindowRow`]; `WindowRow::constraint` turns each into Aodh's form on submit.

use crate::components::reveal::Reveal;
use leptos::prelude::*;

use crate::components::datetime::TimePicker;
use crate::components::widgets::InfoTip;
use crate::i18n::{K, Lang, t, use_i18n, weekday_short};
use crate::model::{WEEKDAYS, WEEKEND, WindowRow, clock_minutes};

/// One window: its key and the row.
type Entry = (usize, RwSignal<WindowRow>);

/// Time zones offered as suggestions; any IANA name can be typed.
const ZONES: [&str; 8] = [
    "UTC",
    "Europe/Madrid",
    "Atlantic/Canary",
    "Europe/London",
    "Europe/Berlin",
    "America/New_York",
    "America/Sao_Paulo",
    "Asia/Tokyo",
];

/// The days of a row in words: *Every day*, *Mon–Fri*, *Sat–Sun* or the days listed.
pub fn days_text(lang: Lang, days: &[u8]) -> String {
    let mut d: Vec<u8> = days.iter().copied().filter(|d| *d < 7).collect();
    d.sort_unstable();
    d.dedup();
    let names = weekday_short(lang);
    match d.as_slice() {
        [] | [0, 1, 2, 3, 4, 5, 6] => t(lang, K::EveryDay).into(),
        x if x == WEEKDAYS => format!("{}–{}", names[0], names[4]),
        x if x == WEEKEND => format!("{}–{}", names[5], names[6]),
        x => x.iter().map(|i| names[*i as usize]).collect::<Vec<_>>().join(", "),
    }
}

/// What a window means, in one line: `Mon–Fri, 09:00–18:00 · Europe/Madrid`, or the cron start
/// and its minutes for a custom one; the time zone is UTC when empty.
pub fn window_summary(lang: Lang, r: &WindowRow) -> String {
    let zone = Some(r.timezone.trim()).filter(|z| !z.is_empty()).unwrap_or("UTC");
    let when = if r.custom {
        format!("cron {} · {} {}", r.cron.trim(), r.minutes.trim(), t(lang, K::Minutes))
    } else {
        let next = match (clock_minutes(&r.from), clock_minutes(&r.until)) {
            (Some(f), Some(u)) if u <= f => format!(" ({})", t(lang, K::NextDay)),
            _ => String::new(),
        };
        format!(
            "{}, {}–{}{next}",
            days_text(lang, &r.days),
            r.from.trim(),
            r.until.trim()
        )
    };
    format!("{when} · {zone}")
}

/// The next free `window-N` name.
fn free_name(rows: &[WindowRow]) -> String {
    (1..)
        .map(|n| format!("window-{n}"))
        .find(|n| !rows.iter().any(|r| r.name.trim() == n))
        .unwrap_or_default()
}

/// The editor. `initial` is the field's JSON list of [`WindowRow`].
#[component]
pub fn TimeWindows(id: String, labelled_by: String, initial: String, on_change: Callback<String>) -> impl IntoView {
    let i18n = use_i18n();
    let start: Vec<WindowRow> = serde_json::from_str(&initial).unwrap_or_default();
    let next = StoredValue::new(start.len());
    // Each window in its own signal, so typing doesn't rebuild the list (and lose focus).
    let rows: RwSignal<Vec<Entry>> = RwSignal::new(
        start
            .into_iter()
            .enumerate()
            .map(|(i, r)| (i, RwSignal::new(r)))
            .collect(),
    );
    let sync = move || {
        let list: Vec<WindowRow> = rows.with_untracked(|r| r.iter().map(|(_, row)| row.get_untracked()).collect());
        on_change.run(serde_json::to_string(&list).unwrap_or_default());
    };
    // New rows' signals belong to this component, not to the click handler's owner, which a
    // re-render disposes (reading a disposed signal panics and stops the WASM app).
    let owner = StoredValue::new(Owner::current().expect("TimeWindows renders under an owner"));
    let add = move |_| {
        let i = next.get_value();
        next.set_value(i + 1);
        let name = rows.with_untracked(|r| free_name(&r.iter().map(|(_, x)| x.get_untracked()).collect::<Vec<_>>()));
        let entry = owner.with_value(|o| o.with(|| (i, RwSignal::new(WindowRow::new(name)))));
        rows.update(|r| r.push(entry));
        sync();
    };
    let zones = format!("{id}-zones");
    let list_id = zones.clone();
    view! {
        <div class="time-windows" id=id.clone() role="group" aria-labelledby=labelled_by>
            <Reveal open=Signal::derive(move || rows.with(Vec::is_empty))><p class="empty-note">{move || i18n.t(K::NoTimeWindows)}</p></Reveal>
            <For each=move || rows.get() key=|(i, _)| *i let:item>
                <WindowCard item=item zones=zones.clone() sync=Callback::new(move |_| sync())
                    remove=Callback::new(move |i: usize| { rows.update(|r| r.retain(|(j, _)| *j != i)); sync(); })/>
            </For>
            <datalist id=list_id>{ZONES.iter().map(|z| view! { <option value=*z></option> }).collect_view()}</datalist>
            <div><button type="button" class="btn" on:click=add>{move || i18n.t(K::AddTimeWindow)}</button></div>
        </div>
    }
}

/// One window's card.
#[component]
fn WindowCard(item: Entry, zones: String, sync: Callback<()>, remove: Callback<usize>) -> impl IntoView {
    let i18n = use_i18n();
    let (i, row) = item;
    let edit = move |f: Box<dyn Fn(&mut WindowRow)>| {
        row.update(|r| f(r));
        sync.run(());
    };
    let text = move |f: fn(&mut WindowRow, String)| move |ev| edit(Box::new(move |r| f(r, event_target_value(&ev))));
    let fid = move |what: &str| format!("tw{i}-{what}");
    let toggle_custom = move |on: bool| {
        edit(Box::new(move |r| {
            if on {
                // The cron start and minutes of what the chips said, so the schedule stays.
                if let Ok((start, secs)) = r.schedule() {
                    r.cron = start;
                    r.minutes = (secs / 60).to_string();
                }
            } else if let Ok(c) = r.constraint() {
                let back = WindowRow::from_constraint(&c);
                if !back.custom {
                    (r.days, r.from, r.until) = (back.days, back.from, back.until);
                }
            }
            r.custom = on;
        }))
    };
    let custom = move || row.with(|r| r.custom);
    let day_chips = move || {
        let names = weekday_short(i18n.lang());
        (0..7u8)
            .map(|d| {
                let on = move || row.with(|r| r.days.contains(&d) || r.days.is_empty());
                view! {
                    <button type="button" class="radio-chip day-chip" aria-pressed=move || on().to_string()
                        on:click=move |_| edit(Box::new(move |r| {
                            if r.days.is_empty() { r.days = (0..7).collect(); }
                            if let Some(k) = r.days.iter().position(|x| *x == d) { r.days.remove(k); } else { r.days.push(d); r.days.sort_unstable(); }
                            if r.days.len() == 7 { r.days.clear(); }
                        }))>
                        {names[d as usize]}
                    </button>
                }
            })
            .collect_view()
    };
    let quick = move |label: K, days: &'static [u8]| {
        view! {
            <button type="button" class="btn btn-link" on:click=move |_| edit(Box::new(move |r| r.days = days.to_vec()))>
                {move || i18n.t(label)}
            </button>
        }
    };
    let schedule = move || row.with(|r| r.schedule());
    view! {
        <div class="window-card">
            <div class="window-top">
                <div class="field w-xs"><div class="float-row"><div class="float">
                    <input id=fid("name") type="text" placeholder=" " prop:value=move || row.with(|r| r.name.clone()) on:input=text(|r, v| r.name = v)/>
                    <label for=fid("name")>{move || i18n.t(K::Name)}" *"</label>
                </div></div></div>
                <div class="field w-m"><div class="float-row"><div class="float">
                    <input id=fid("zone") type="text" list=zones placeholder=" " prop:value=move || row.with(|r| r.timezone.clone()) on:input=text(|r, v| r.timezone = v)/>
                    <label for=fid("zone")>{move || i18n.t(K::TimezoneUtcWhenEmpty)}</label>
                </div></div></div>
                <div class="field check switch"><div class="check-head"><label>
                    <input type="checkbox" role="switch" prop:checked=custom on:change=move |ev| toggle_custom(event_target_checked(&ev))/>
                    <span>{move || i18n.t(K::CustomCron)}</span>
                </label></div></div>
                <span class="grow"></span>
                <button type="button" class="btn btn-link danger" on:click=move |_| remove.run(i)>{move || i18n.t(K::Remove)}</button>
            </div>
            <Show when=move || !custom()>
                <div class="window-line">
                    <div class="window-days" role="group" aria-label=move || i18n.t(K::Days)>
                        <span class="field-label">{move || i18n.t(K::Days)}</span>
                        <div class="radio-chips">{day_chips}</div>
                    </div>
                    <div class="window-quick">
                        {quick(K::EveryDay, &[])}{quick(K::Weekdays, &WEEKDAYS)}{quick(K::Weekend, &WEEKEND)}
                    </div>
                </div>
                <div class="window-line">
                    <div class="field w-xs"><span class="field-label">{move || i18n.t(K::From)}</span>
                        <TimePicker id=fid("from") value=Signal::derive(move || row.with(|r| r.from.clone())) now=false
                            on_change=Callback::new(move |v: String| edit(Box::new(move |r| r.from = v.clone())))/></div>
                    <div class="field w-xs"><span class="field-label">{move || i18n.t(K::Until)}</span>
                        <TimePicker id=fid("until") value=Signal::derive(move || row.with(|r| r.until.clone())) now=false
                            on_change=Callback::new(move |v: String| edit(Box::new(move |r| r.until = v.clone())))/></div>
                    <small class="muted window-hint">{move || i18n.t(K::PastMidnightHint)}</small>
                </div>
            </Show>
            <Show when=custom>
                <div class="window-line">
                    <div class="field w-m"><div class="float-row"><div class="float">
                        <input id=fid("cron") type="text" class="mono" placeholder=" " prop:value=move || row.with(|r| r.cron.clone()) on:input=text(|r, v| r.cron = v)/>
                        <label for=fid("cron")>{move || i18n.t(K::CronStart)}" *"</label>
                    </div>
                    <InfoTip text=t(i18n.lang(), K::TipCronStart).to_string() label=t(i18n.lang(), K::CronStart).to_string() id=fid("cron-tip")/>
                    </div></div>
                    <div class="field w-xs"><div class="float-row"><div class="float has-suffix">
                        <input id=fid("min") type="text" inputmode="numeric" placeholder=" " prop:value=move || row.with(|r| r.minutes.clone()) on:input=text(|r, v| r.minutes = v)/>
                        <label for=fid("min")>{move || i18n.t(K::Duration)}" *"</label>
                        <span class="suffix" aria-hidden="true">{move || i18n.t(K::Minutes)}</span>
                    </div></div></div>
                    <small class="muted window-hint">{move || i18n.t(K::CronFieldsHint)}</small>
                </div>
            </Show>
            <div class="window-summary" aria-live="polite">
                <span class="window-pill">{move || row.with(|r| window_summary(i18n.lang(), r))}</span>
                {move || match schedule() {
                    Ok((start, secs)) => view! { <code class="muted">{format!("start {start} · duration {secs} s")}</code> }.into_any(),
                    Err(e) => view! { <small class="field-error">{e}</small> }.into_any(),
                }}
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summaries_read_like_the_schedule() {
        let r = WindowRow {
            timezone: "Europe/Madrid".into(),
            ..WindowRow::new("office")
        };
        assert_eq!(window_summary(Lang::EnUs, &r), "Mon–Fri, 09:00–18:00 · Europe/Madrid");
        let night = WindowRow {
            days: WEEKEND.to_vec(),
            from: "22:00".into(),
            until: "06:00".into(),
            ..WindowRow::new("n")
        };
        assert_eq!(
            window_summary(Lang::EsEs, &night),
            "sáb–dom, 22:00–06:00 (día siguiente) · UTC"
        );
        assert_eq!(days_text(Lang::EnUs, &[]), "Every day");
        assert_eq!(days_text(Lang::EnUs, &[0, 2]), "Mon, Wed");
        let custom = WindowRow {
            custom: true,
            cron: "*/15 * * * *".into(),
            minutes: "5".into(),
            ..WindowRow::new("c")
        };
        assert_eq!(window_summary(Lang::EnUs, &custom), "cron */15 * * * * · 5 min · UTC");
    }

    #[test]
    fn new_windows_get_a_free_name() {
        let rows = [WindowRow::new("window-1"), WindowRow::new("office")];
        assert_eq!(free_name(&rows), "window-2");
    }
}
