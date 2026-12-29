//! The *Query* field of `prometheus` alarms: a *Wizard* | *Raw query* switch. The wizard picks a
//! Ceilometer metric, the instances (or every instance of the project), how several are combined
//! and the rate window, and shows the PromQL it writes ([`PromWizard::to_query`]); the raw mode is
//! the plain PromQL box. The field's value is the query either way, so the alarm's submit doesn't
//! change. An existing query opens in the wizard only when [`PromWizard::parse`] reads it back.

use crate::components::reveal::Reveal;
use leptos::prelude::*;

use crate::components::dialog::filter_matches;
use crate::components::select::Combo;
use crate::i18n::{K, Lang, t, use_i18n};
use crate::model::{Choice, PROM_WINDOWS, PromCombine, PromMetric, PromScope, PromWizard};

/// The metric's name and unit as the chips show them.
pub fn metric_keys(m: PromMetric) -> (K, K) {
    match m {
        PromMetric::Cpu => (K::QwCpu, K::QwCpuUnit),
        PromMetric::Memory => (K::QwMemory, K::QwMemoryUnit),
        PromMetric::DiskRead => (K::QwDiskRead, K::QwRateUnit),
        PromMetric::DiskWrite => (K::QwDiskWrite, K::QwRateUnit),
        PromMetric::NetIn => (K::QwNetIn, K::QwRateUnit),
        PromMetric::NetOut => (K::QwNetOut, K::QwRateUnit),
    }
}

fn combine_key(c: PromCombine) -> K {
    match c {
        PromCombine::Avg => K::QwAvg,
        PromCombine::Max => K::QwMax,
        PromCombine::Min => K::QwMin,
        PromCombine::Sum => K::QwSum,
    }
}

/// What the wizard's query measures, in one line: `CPU usage (% of one vCPU) · web-1 · rate over
/// 5 min`. `name` gives an instance's name from its ID.
pub fn meaning(lang: Lang, w: &PromWizard, name: impl Fn(&str) -> String) -> String {
    let (m, u) = metric_keys(w.metric);
    let mut parts = vec![format!("{} ({})", t(lang, m), t(lang, u))];
    parts.push(match &w.scope {
        PromScope::Project(_) => t(lang, K::QwAllProjectLower).to_string(),
        PromScope::Instances(ids) if ids.len() == 1 => name(&ids[0]),
        PromScope::Instances(ids) => format!("{} {}", ids.len(), t(lang, K::QwInstancesLower)),
    });
    if w.combines() {
        parts.push(t(lang, combine_key(w.combine)).to_lowercase());
    }
    if w.metric.counter() {
        parts.push(format!(
            "{} {} {}",
            t(lang, K::QwRateOver),
            w.window_min,
            t(lang, K::Minutes)
        ));
    }
    parts.join(" · ")
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Wizard,
    Raw,
}

/// The field. `initial` is the alarm's query (empty for a new one); `servers` the project's
/// instances (`ChoiceSet::Servers`, `None` while loading); `project` the session's project ID.
#[component]
pub fn PromqlWizard(
    id: String,
    labelled_by: String,
    initial: String,
    servers: Signal<Option<Vec<Choice>>>,
    project: String,
    on_change: Callback<String>,
) -> impl IntoView {
    let i18n = use_i18n();
    let parsed = PromWizard::parse(&initial);
    let start_raw = parsed.is_none() && !initial.trim().is_empty();
    let wiz = RwSignal::new(parsed.unwrap_or_default());
    let mode = RwSignal::new(if start_raw { Mode::Raw } else { Mode::Wizard });
    let raw = RwSignal::new(initial.clone());
    // Opened on the raw box because the wizard can't read the query.
    let cant_read = RwSignal::new(start_raw);
    // Asked to switch to the wizard from a query it can't read.
    let confirm = RwSignal::new(false);
    let filter = RwSignal::new(String::new());
    // The instances picked before switching to the whole project, to come back to.
    let kept = RwSignal::new(Vec::<String>::new());
    let project = StoredValue::new(project);

    let query = move || wiz.with(|w| w.to_query().unwrap_or_default());
    let emit = move || {
        on_change.run(match mode.get_untracked() {
            Mode::Wizard => query(),
            Mode::Raw => raw.get_untracked(),
        })
    };
    let set_wiz = move |f: Box<dyn Fn(&mut PromWizard)>| {
        wiz.update(|w| f(w));
        emit();
    };
    let to_raw = move || {
        if mode.get_untracked() == Mode::Wizard {
            let q = query();
            if !q.is_empty() {
                raw.set(q);
            }
        }
        mode.set(Mode::Raw);
        cant_read.set(false);
        emit();
    };
    let to_wizard = move || {
        if mode.get_untracked() == Mode::Wizard {
            return;
        }
        let q = raw.get_untracked();
        match PromWizard::parse(&q) {
            Some(w) => {
                wiz.set(w);
                mode.set(Mode::Wizard);
                emit();
            }
            None if q.trim().is_empty() => {
                mode.set(Mode::Wizard);
                emit();
            }
            None => {
                cant_read.set(false);
                confirm.set(true);
            }
        }
    };

    let picked = move || match wiz.with(|w| w.scope.clone()) {
        PromScope::Instances(ids) => ids,
        PromScope::Project(_) => Vec::new(),
    };
    let all_project = move || wiz.with(|w| matches!(w.scope, PromScope::Project(_)));
    // The project's instances, and the IDs the alarm had that it lacks (deleted since) labelled
    // by ID. Read once: ticking a box must not rebuild the list.
    let opened_with = StoredValue::new(match wiz.with_untracked(|w| w.scope.clone()) {
        PromScope::Instances(ids) => ids,
        PromScope::Project(_) => Vec::new(),
    });
    let rows = move || {
        servers.get().map(|mut list| {
            for idv in opened_with.get_value() {
                if !list.iter().any(|c| c.value == idv) {
                    list.push(Choice::new(idv.clone(), idv));
                }
            }
            list
        })
    };
    let name_of = move |idv: &str| {
        servers
            .with_untracked(|l| {
                l.as_ref()
                    .and_then(|l| l.iter().find(|c| c.value == idv).map(|c| c.label.clone()))
            })
            .unwrap_or_else(|| idv.to_string())
    };
    let toggle = move |idv: String, on: bool| {
        set_wiz(Box::new(move |w| {
            let mut ids = match &w.scope {
                PromScope::Instances(ids) => ids.clone(),
                PromScope::Project(_) => Vec::new(),
            };
            ids.retain(|x| *x != idv);
            if on {
                ids.push(idv.clone());
            }
            w.scope = PromScope::Instances(ids);
        }))
    };
    let scope_all = move |all: bool| {
        if all == all_project() {
            return;
        }
        if all {
            kept.set(picked());
        }
        let back = kept.get_untracked();
        let p = project.get_value();
        set_wiz(Box::new(move |w| {
            w.scope = if all {
                PromScope::Project(p.clone())
            } else {
                PromScope::Instances(back.clone())
            };
        }))
    };

    let combines = move || wiz.with(PromWizard::combines);
    let counter = move || wiz.with(|w| w.metric.counter());
    let combine_opts = Signal::derive(move || {
        let lang = i18n.lang();
        Some(
            PromCombine::ALL
                .iter()
                .map(|c| Choice::new(c.op(), t(lang, combine_key(*c))))
                .collect(),
        )
    });
    let window_opts = Signal::derive(move || {
        let lang = i18n.lang();
        Some(
            PROM_WINDOWS
                .iter()
                .map(|m| Choice::new(m.to_string(), format!("{m} {}", t(lang, K::Minutes))))
                .collect(),
        )
    });
    let (combine_id, window_id, raw_id) = (format!("{id}-combine"), format!("{id}-window"), format!("{id}-raw"));
    let (combine_for, window_for, raw_label) = (combine_id.clone(), window_id.clone(), labelled_by.clone());

    view! {
        <div class="seg qw-mode" role="group" aria-labelledby=labelled_by.clone()>
            <button type="button" aria-pressed=move || (mode.get() == Mode::Wizard).to_string() on:click=move |_| to_wizard()>
                {move || i18n.t(K::QwModeWizard)}
            </button>
            <button type="button" aria-pressed=move || (mode.get() == Mode::Raw).to_string() on:click=move |_| to_raw()>
                {move || i18n.t(K::QwModeRaw)}
            </button>
        </div>
        {move || confirm.get().then(|| view! {
            <div class="alert alert-warn qw-alert" role="alert">
                <p>{i18n.t(K::QwReplaceWarn)}</p>
                <div class="qw-alert-actions">
                    <button type="button" class="btn" on:click=move |_| {
                        confirm.set(false);
                        mode.set(Mode::Wizard);
                        emit();
                    }>{i18n.t(K::QwReplace)}</button>
                    <button type="button" class="btn" on:click=move |_| confirm.set(false)>{i18n.t(K::QwKeepRaw)}</button>
                </div>
            </div>
        })}
        {move || cant_read.get().then(|| view! {
            <div class="alert alert-info qw-alert">{i18n.t(K::QwCantRead)}</div>
        })}
        <div class="qw" id=id.clone() role="group" aria-labelledby=labelled_by.clone()
            style:display=move || if mode.get() == Mode::Wizard { "" } else { "none" }>
            <div class="field">
                <span class="field-label">{move || i18n.t(K::QwWhat)}</span>
                <div class="radio-chips" role="radiogroup">
                    {PromMetric::ALL.into_iter().map(|m| {
                        let (name, unit) = metric_keys(m);
                        let on = move || wiz.with(|w| w.metric == m);
                        view! {
                            <button type="button" class="radio-chip qw-chip" role="radio" aria-checked=move || on().to_string()
                                on:click=move |_| set_wiz(Box::new(move |w| w.metric = m))>
                                {move || i18n.t(name)}<small>{move || i18n.t(unit)}</small>
                            </button>
                        }
                    }).collect_view()}
                </div>
            </div>
            <div class="field">
                <span class="field-label">{move || i18n.t(K::QwWhich)}</span>
                <div class="radio-chips" role="radiogroup">
                    <button type="button" class="radio-chip" role="radio" aria-checked=move || (!all_project()).to_string()
                        on:click=move |_| scope_all(false)>{move || i18n.t(K::QwSome)}</button>
                    <button type="button" class="radio-chip" role="radio" aria-checked=move || all_project().to_string()
                        on:click=move |_| scope_all(true)>{move || i18n.t(K::QwAllProject)}</button>
                </div>
                <Reveal open=Signal::derive(move || !all_project())>
                    <div class="multi-filter">
                        <input type="search" class="pick-filter" placeholder=move || i18n.t(K::FilterPlaceholder)
                            aria-label=move || i18n.t(K::FilterPlaceholder) prop:value=move || filter.get()
                            on:input=move |ev| filter.set(event_target_value(&ev))/>
                        <small class="muted">{move || format!("{} {}", picked().len(), i18n.t(K::NSelected))}</small>
                    </div>
                    <div class="multi" role="group" aria-label=move || i18n.t(K::QwWhich)>
                        {move || match rows() {
                            None => view! { <span class="muted">{i18n.t(K::LoadingChoices)}</span> }.into_any(),
                            Some(list) if list.is_empty() => view! { <span class="muted">{i18n.t(K::QwNoInstances)}</span> }.into_any(),
                            Some(list) => list.into_iter().map(|c| {
                                let (v, v2) = (c.value.clone(), c.value.clone());
                                let checked = move || picked().contains(&v);
                                let (lbl, val) = (c.label.clone(), c.value.clone());
                                let hidden = move || filter.with(|q| !filter_matches(q, &lbl, &val));
                                let show_id = (c.label != c.value).then(|| c.value.clone());
                                view! {
                                    <label class="multi-item" style:display=move || if hidden() { "none" } else { "" }>
                                        <input type="checkbox" prop:checked=checked
                                            on:change=move |ev| toggle(v2.clone(), event_target_checked(&ev))/>
                                        <span>{c.label}" "{show_id.map(|i| view! { <small class="muted mono">{i}</small> })}</span>
                                    </label>
                                }
                            }).collect_view().into_any(),
                        }}
                    </div>
                </Reveal>
                <small class="muted">{move || i18n.t(if all_project() { K::QwAllProjectHelp } else { K::QwSomeHelp })}</small>
            </div>
            <div class="field half" class:qw-off=move || !combines()>
                <div class="float-row"><div class="float">
                    <Combo id=combine_id options=combine_opts required=true
                        value=Signal::derive(move || wiz.with(|w| w.combine.op().to_string()))
                        on_change=Callback::new(move |v: String| {
                            if let Some(c) = PromCombine::ALL.into_iter().find(|c| c.op() == v) {
                                set_wiz(Box::new(move |w| w.combine = c));
                            }
                        })/>
                    <label for=combine_for>{move || i18n.t(K::QwCombine)}</label>
                </div></div>
                <small class="muted">{move || i18n.t(K::QwCombineHelp)}</small>
            </div>
            <div class="field half" class:qw-off=move || !counter()>
                <div class="float-row"><div class="float">
                    <Combo id=window_id options=window_opts required=true
                        value=Signal::derive(move || wiz.with(|w| w.window_min.to_string()))
                        on_change=Callback::new(move |v: String| {
                            if let Ok(m) = v.parse::<u32>() {
                                set_wiz(Box::new(move |w| w.window_min = m));
                            }
                        })/>
                    <label for=window_for>{move || i18n.t(K::QwOver)}</label>
                </div></div>
                <small class="muted">{move || i18n.t(if counter() { K::QwOverHelp } else { K::QwOverGauge })}</small>
            </div>
            <div class="qw-preview">
                <div class="qw-preview-head">
                    <span class="field-label">{move || i18n.t(K::QwPreview)}</span>
                    <button type="button" class="link-button" on:click=move |_| to_raw()>{move || i18n.t(K::QwEditRaw)}</button>
                </div>
                <pre aria-live="polite">{move || { let q = query(); if q.is_empty() { "—".to_string() } else { q } }}</pre>
                <small class="muted">{move || {
                    let w = wiz.get();
                    if w.to_query().is_some() { meaning(i18n.lang(), &w, name_of) } else { i18n.t(K::QwPickSome).to_string() }
                }}</small>
            </div>
        </div>
        <div class="qw-raw" style:display=move || if mode.get() == Mode::Raw { "" } else { "none" }>
            <textarea id=raw_id rows="4" aria-labelledby=raw_label prop:value=move || raw.get()
                on:input=move |ev| { raw.set(event_target_value(&ev)); emit(); }></textarea>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_meaning_line() {
        let one = PromWizard {
            scope: PromScope::Instances(vec!["i1".into()]),
            ..Default::default()
        };
        let name = |i: &str| if i == "i1" { "web-1".to_string() } else { i.to_string() };
        assert_eq!(
            meaning(Lang::EnUs, &one, name),
            "CPU usage (% of one vCPU) · web-1 · rate over 5 min"
        );
        let all = PromWizard {
            metric: PromMetric::Memory,
            scope: PromScope::Project("p".into()),
            combine: PromCombine::Max,
            window_min: 10,
        };
        assert_eq!(
            meaning(Lang::EsEs, &all, name),
            "Memoria usada (MB) · todas las instancias del proyecto · máximo"
        );
        let two = PromWizard {
            metric: PromMetric::NetOut,
            scope: PromScope::Instances(vec!["i1".into(), "i2".into()]),
            combine: PromCombine::Sum,
            window_min: 15,
        };
        assert_eq!(
            meaning(Lang::EnUs, &two, name),
            "Network out (bytes/s) · 2 instances · sum · rate over 15 min"
        );
    }
}
