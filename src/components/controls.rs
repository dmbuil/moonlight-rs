//! Mística's controls for dialog fields (`dialog::Look`): the *Counter* and single choices drawn
//! as chips or selectable cards. Each keeps the string value of the field kind it draws.

use std::time::Duration;

use leptos::prelude::*;

use crate::components::select::Combo;
use crate::components::widgets::az_color;
use crate::i18n::{K, use_i18n};
use crate::model::Choice;

/// How long a counter button is held before it starts repeating.
const HOLD_MS: u64 = 400;

/// Zones beyond this many are listed in a select: chips would take several lines.
const ZONE_CHIPS: usize = 5;

/// `value` moved by `delta`, kept within `min..=max`; anything that is not a number starts at
/// `min`.
fn counted(value: &str, delta: i64, min: i64, max: i64) -> i64 {
    value
        .trim()
        .parse::<i64>()
        .map_or(min, |v| v.saturating_add(delta))
        .clamp(min, max)
}

/// The `n`th repeat (from 0) of a held counter button: how far it steps, and the milliseconds
/// until the next. It speeds up, then moves in tens.
fn repeat(n: u32) -> (i64, u64) {
    let step = if n >= 25 { 10 } else { 1 };
    let wait = 160_u64.saturating_sub(12 * u64::from(n + 1)).max(50);
    (step, wait)
}

/// Repeats `step` in `sign`'s direction after `wait` ms, until it reports no change or the timer
/// is cleared.
fn hold(timer: StoredValue<Option<TimeoutHandle>>, step: Callback<i64, bool>, sign: i64, n: u32, wait: u64) {
    let next = set_timeout_with_handle(
        move || {
            let (by, wait) = repeat(n);
            if step.try_run(sign * by) == Some(true) {
                hold(timer, step, sign, n + 1, wait);
            }
        },
        Duration::from_millis(wait),
    )
    .ok();
    if let Some(old) = timer.try_update_value(|t| std::mem::replace(t, next)).flatten() {
        old.clear();
    }
}

/// Mística's *Counter*: − and + around a number that can also be typed. One step per click or
/// key press; held, a button repeats.
#[component]
pub fn Counter(
    #[prop(into)] id: String,
    min: i64,
    max: i64,
    value: Signal<String>,
    on_change: Callback<String>,
    invalid: Signal<Option<&'static str>>,
    described: Signal<Option<String>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let timer = StoredValue::new(None::<TimeoutHandle>);
    let stop = move || {
        if let Some(h) = timer.try_update_value(Option::take).flatten() {
            h.clear();
        }
    };
    on_cleanup(stop);
    let step = Callback::new(move |delta: i64| {
        let Some(old) = value.try_get_untracked() else {
            return false;
        };
        let new = counted(&old, delta, min, max).to_string();
        let changed = new != old;
        if changed {
            on_change.run(new);
        }
        changed
    });
    let button = move |sign: i64, label: K, text: &'static str| {
        let at_limit = move || value.with(|v| counted(v, 0, min, max)) == if sign < 0 { min } else { max };
        view! {
            <button type="button" class="counter-btn" aria-label=move || i18n.t(label) title=move || i18n.t(label)
                disabled=at_limit
                on:pointerdown=move |ev: leptos::ev::PointerEvent| {
                    if ev.button() != 0 {
                        return;
                    }
                    // The release reaches the button even if the pointer slides off it.
                    #[cfg(feature = "hydrate")]
                    {
                        use wasm_bindgen::JsCast;
                        if let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
                            let _ = el.set_pointer_capture(ev.pointer_id());
                        }
                    }
                    if step.run(sign) {
                        hold(timer, step, sign, 0, HOLD_MS);
                    }
                }
                on:pointerup=move |_| stop()
                on:pointercancel=move |_| stop()
                on:lostpointercapture=move |_| stop()
                // A held finger would otherwise open the context menu.
                on:contextmenu=|ev| ev.prevent_default()
                // Enter and Space: a click with no pointer behind it (`detail` 0).
                on:click=move |ev| {
                    if ev.detail() == 0 {
                        step.run(sign);
                    }
                }>{text}</button>
        }
    };
    view! {
        <div class="counter">
            {button(-1, K::OneLess, "−")}
            <input id=id type="number" inputmode="numeric" min=min max=max prop:value=move || value.get()
                aria-invalid=move || invalid.get() aria-describedby=move || described.get()
                on:input=move |ev| on_change.run(event_target_value(&ev))
                on:change=move |ev| on_change.run(counted(&event_target_value(&ev), 0, min, max).to_string())/>
            {button(1, K::OneMore, "+")}
        </div>
    }
}

/// How [`Radios`] draws its options.
#[derive(Clone, Debug, PartialEq)]
pub enum RadioStyle {
    /// Chips.
    Chips,
    /// Availability zones as chips in their colour (`widgets::az_color`); a select once there
    /// are more than [`ZONE_CHIPS`].
    Zones,
    /// Selectable cards, with a line of explanation per value.
    Cards(Vec<(String, String)>),
    /// Chips with a dot, each in the colour of a `widgets::Tone` class (`ok`, `off`, `warn`,
    /// `err`), as the value's pill shows elsewhere (an alarm's severity).
    Tones(Vec<(String, &'static str)>),
}

/// The option a radio group's key moves to: arrows wrap around, *Home* and *End* jump.
pub fn radio_step(current: usize, len: usize, key: &str) -> Option<usize> {
    if len == 0 {
        return None;
    }
    match key {
        "ArrowRight" | "ArrowDown" => Some((current + 1) % len),
        "ArrowLeft" | "ArrowUp" => Some((current + len - 1) % len),
        "Home" => Some(0),
        "End" => Some(len - 1),
        _ => None,
    }
}

/// One choice of a few, all in sight: a WAI-ARIA radio group of chips or cards. `empty_label`
/// adds a first option with the empty value (*Any Availability Zone*).
#[component]
pub fn Radios(
    #[prop(into)] id: String,
    #[prop(into)] labelled_by: String,
    style: RadioStyle,
    /// `None` while loading.
    options: Signal<Option<Vec<Choice>>>,
    value: Signal<String>,
    empty_label: Option<String>,
    required: bool,
    on_change: Callback<String>,
) -> impl IntoView {
    let i18n = use_i18n();
    // Rebuilt only when the options themselves change, so the focused button stays.
    let list = Memo::new(move |_| options.get());
    move || {
        let Some(list) = list.get() else {
            return view! { <span class="muted" id=id.clone()>{i18n.t(K::LoadingChoices)}</span> }.into_any();
        };
        if style == RadioStyle::Zones && list.len() > ZONE_CHIPS {
            return view! {
                <Combo id=id.clone() options=Signal::derive(move || Some(list.clone())) value=value required=required
                    empty_label=empty_label.clone() on_change=on_change/>
            }
            .into_any();
        }
        let all: Vec<Choice> = empty_label
            .clone()
            .map(|l| Choice::new("", l))
            .into_iter()
            .chain(list)
            .collect();
        let values = StoredValue::new(all.iter().map(|c| c.value.clone()).collect::<Vec<_>>());
        let at = move || values.with_value(|v| value.with(|x| v.iter().position(|v| v == x)));
        let keys = move |ev: leptos::ev::KeyboardEvent| {
            let len = values.with_value(Vec::len);
            let Some(next) = radio_step(at().unwrap_or(0), len, &ev.key()) else {
                return;
            };
            ev.prevent_default();
            on_change.run(values.with_value(|v| v[next].clone()));
            #[cfg(feature = "hydrate")]
            {
                use wasm_bindgen::JsCast;
                let group = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok());
                let button = group
                    .and_then(|g| g.query_selector_all("[role=radio]").ok())
                    .and_then(|l| l.item(next as u32))
                    .and_then(|n| n.dyn_into::<web_sys::HtmlElement>().ok());
                if let Some(b) = button {
                    let _ = b.focus();
                }
            }
        };
        let cards = matches!(style, RadioStyle::Cards(_));
        let buttons = all
            .into_iter()
            .enumerate()
            .map(|(i, c)| {
                let on = move || at() == Some(i);
                // One tab stop: the checked option, or the first while none is.
                let tab = move || if at().unwrap_or(0) == i { "0" } else { "-1" };
                let zone = (style == RadioStyle::Zones && !c.value.is_empty()).then(|| {
                    let (light, dark) = az_color(&c.value);
                    format!("--az:{light};--az-dark:{dark}")
                });
                let note = match &style {
                    RadioStyle::Cards(notes) => notes.iter().find(|(v, _)| *v == c.value).map(|(_, n)| n.clone()),
                    _ => None,
                };
                let tone = match &style {
                    RadioStyle::Tones(tones) => tones.iter().find(|(v, _)| *v == c.value).map(|(_, t)| *t),
                    _ => None,
                };
                let class = match (cards, tone) {
                    (true, _) => "radio-card".to_string(),
                    (false, Some(t)) => format!("radio-chip tone {t}"),
                    (false, None) => "radio-chip".to_string(),
                };
                let v = c.value.clone();
                let tinted = zone.is_some();
                view! {
                    <button type="button" role="radio" class=class
                        class:zone=tinted style=zone aria-checked=move || on().to_string() tabindex=tab
                        data-value=c.value.clone() on:click=move |_| on_change.run(v.clone())>
                        {if cards {
                            view! {
                                <span class="radio-dot" aria-hidden="true"></span>
                                <span class="radio-text"><strong>{c.label}</strong>{note.map(|n| view! { <small>{n}</small> })}</span>
                            }.into_any()
                        } else {
                            c.label.into_any()
                        }}
                    </button>
                }
            })
            .collect_view();
        view! {
            <div class=if cards { "radio-cards" } else { "radio-chips" } id=id.clone() role="radiogroup"
                aria-labelledby=labelled_by.clone() on:keydown=keys>{buttons}</div>
        }
        .into_any()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_counter_stays_within_its_bounds() {
        assert_eq!(counted("1", 1, 1, 100), 2);
        assert_eq!(counted("1", -1, 1, 100), 1);
        assert_eq!(counted("95", 10, 1, 100), 100);
        assert_eq!(counted("", 1, 1, 100), 1, "nothing typed starts at the minimum");
        assert_eq!(counted("500", 0, 1, 100), 100);
        assert_eq!(counted("abc", 0, 1, 100), 1);
    }

    #[test]
    fn a_held_counter_speeds_up_and_then_moves_in_tens() {
        let all: Vec<(i64, u64)> = (0..40).map(repeat).collect();
        assert_eq!(all[0], (1, 148));
        assert!(all.windows(2).all(|w| w[1].1 <= w[0].1), "never slower");
        assert_eq!(all[24].0, 1);
        assert_eq!(all[25], (10, 50));
    }

    #[test]
    fn radio_keys_wrap_and_jump() {
        assert_eq!(radio_step(0, 3, "ArrowLeft"), Some(2));
        assert_eq!(radio_step(2, 3, "ArrowDown"), Some(0));
        assert_eq!(radio_step(1, 3, "Home"), Some(0));
        assert_eq!(radio_step(1, 3, "End"), Some(2));
        assert_eq!(radio_step(1, 3, "a"), None);
        assert_eq!(radio_step(0, 0, "End"), None);
    }
}
