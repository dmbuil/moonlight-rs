//! Picking rows of a table: Horizon's *Allocated / Available* pair ([`PickTable`]) and the
//! launch wizard's single list ([`PickList`]), with radios or check boxes, a search, and the
//! picked ones as chips in their order. Options that cannot be used (e.g. a flavor too small
//! for the image) stay visible, greyed out, with the reason. Both submit the same value.

use std::collections::HashSet;

use leptos::prelude::*;

use crate::components::controls::{RadioStyle, Radios};
use crate::components::widgets::{ImagePills, Pill, Tone};
use crate::i18n::{K, Lang, list_count, resource_status, selected_of, use_i18n};
use crate::model::{Choice, ChoiceSet};
use crate::prefs::FlavorFamily;

/// How a raw cell is shown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fmt {
    Text,
    /// `true`/`false` → Yes/No
    YesNo,
    /// `true`/`false` → Up/Down (admin state)
    UpDown,
    /// Localised status word
    State,
    /// What a port belongs to: `router` / `instance` → Router / Instance
    Device,
    /// A firewall rule's `allow` / `deny` / `reject`
    FwAction,
    /// A firewall rule's protocol, upper case; empty → *Any*
    Protocol,
}

/// Columns of each choice set, matching `mapping::*_choices` cells and the
/// columns of Horizon's wizard tables.
pub fn columns(set: Option<ChoiceSet>) -> Vec<(K, Fmt)> {
    use Fmt::*;
    use K::*;
    match set {
        Some(ChoiceSet::LaunchImages | ChoiceSet::InstanceSnapshots) => {
            vec![
                (Name, Text),
                (Updated, Text),
                (Size, Text),
                (Format, Text),
                (Visibility, Text),
            ]
        }
        Some(ChoiceSet::AvailableVolumes) => {
            vec![
                (Name, Text),
                (Description, Text),
                (Size, Text),
                (Type, Text),
                (AvailabilityZone, Text),
            ]
        }
        Some(ChoiceSet::VolumeSnapshots) => vec![
            (Name, Text),
            (Description, Text),
            (Size, Text),
            (Created, Text),
            (Status, State),
        ],
        Some(ChoiceSet::Flavors) => vec![
            (Name, Text),
            (Vcpus, Text),
            (Ram, Text),
            (TotalDisk, Text),
            (RootDisk, Text),
            (EphemeralDisk, Text),
            (Public, YesNo),
        ],
        Some(ChoiceSet::Networks) => vec![
            (Network, Text),
            (SubnetsAssociated, Text),
            (Shared, YesNo),
            (AdminState, UpDown),
            (Status, State),
        ],
        Some(ChoiceSet::FreePorts) => vec![(Name, Text), (IpAddress, Text), (AdminState, UpDown), (Status, State)],
        Some(ChoiceSet::RouterPorts) => vec![
            (Name, Text),
            (Network, Text),
            (IpAddress, Text),
            (AdminState, UpDown),
            (Status, State),
        ],
        // Ports are seldom named: what they belong to comes first.
        Some(ChoiceSet::FirewallPorts) => vec![
            (K::Device, Text),
            (Type, Fmt::Device),
            (IpAddresses, Text),
            (Port, Text),
        ],
        Some(ChoiceSet::FirewallRules) => vec![(Name, Text), (Action, FwAction), (K::Protocol, Fmt::Protocol)],
        Some(ChoiceSet::SecurityGroups | ChoiceSet::SecurityGroupIds) => vec![(Name, Text), (Description, Text)],
        Some(ChoiceSet::KeyPairs) => vec![(Name, Text), (Type, Text), (Fingerprint, Text)],
        Some(ChoiceSet::ServerGroups) => vec![(Name, Text), (Policy, Text)],
        Some(ChoiceSet::AllProjects) => vec![(Project, Text)],
        Some(ChoiceSet::AllComputeHosts) => vec![(Host, Text)],
        _ => vec![(Name, Text)],
    }
}

/// A raw cell of a choice as the column's [`Fmt`] shows it; unknown values pass through.
fn cell(lang: Lang, fmt: Fmt, raw: &str) -> String {
    let t = |k| crate::i18n::t(lang, k).to_string();
    match (fmt, raw) {
        (Fmt::YesNo, "true") => t(K::Yes),
        (Fmt::YesNo, "false") => t(K::No),
        (Fmt::UpDown, "true") => t(K::Up),
        (Fmt::UpDown, "false") => t(K::Down),
        (Fmt::State, s) if !s.is_empty() => resource_status(lang, s),
        (Fmt::Device, "router") => t(K::Router),
        (Fmt::Device, "instance") => t(K::Instance),
        (Fmt::FwAction, "allow") => t(K::FirewallAllow),
        (Fmt::FwAction, "deny") => t(K::FirewallDeny),
        (Fmt::FwAction, "reject") => t(K::FirewallReject),
        (Fmt::Protocol, "") => t(K::AnyValue),
        (Fmt::Protocol, p) => p.to_uppercase(),
        (_, "") => "-".into(),
        (_, s) => s.to_string(),
    }
}

/// What an empty *Available* table says: nothing to choose at all, everything
/// already chosen, or nothing matching the filter.
fn available_hint(options: usize, left: usize) -> K {
    match (options, left) {
        (0, _) => K::NothingToChoose,
        (_, 0) => K::AllAllocated,
        // Items left but none shown: the filter hides them.
        _ => K::NoMatches,
    }
}

/// The selected values, in order.
pub fn selected(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

/// Adds `id` (at the end); a single pick replaces the current one.
pub fn allocate(value: &str, id: &str, multi: bool) -> String {
    if !multi {
        return id.to_string();
    }
    let mut v = selected(value);
    if !v.iter().any(|x| x == id) {
        v.push(id.to_string());
    }
    v.join(",")
}

/// Removes `id` from the allocated list, keeping the others in order.
pub fn deallocate(value: &str, id: &str) -> String {
    selected(value)
        .into_iter()
        .filter(|x| x != id)
        .collect::<Vec<_>>()
        .join(",")
}

/// Moves `id` one place earlier (network order = NIC order).
pub fn move_up(value: &str, id: &str) -> String {
    let mut v = selected(value);
    if let Some(i) = v.iter().position(|x| x == id).filter(|&i| i > 0) {
        v.swap(i, i - 1);
    }
    v.join(",")
}

/// Moves `id` to the place `over` holds, the others keeping their order (a chip dragged onto
/// another).
pub fn move_to(value: &str, id: &str, over: &str) -> String {
    let mut v = selected(value);
    let (from, to) = (v.iter().position(|x| x == id), v.iter().position(|x| x == over));
    if let (Some(from), Some(to)) = (from, to) {
        let item = v.remove(from);
        v.insert(to, item);
    }
    v.join(",")
}

/// Moves `id` one place earlier (`by` = -1) or later (1), staying within the list.
pub fn nudge(value: &str, id: &str, by: isize) -> String {
    let v = selected(value);
    let other = v
        .iter()
        .position(|x| x == id)
        .and_then(|i| i.checked_add_signed(by))
        .and_then(|i| v.get(i));
    match other {
        Some(other) => move_to(value, id, other),
        None => v.join(","),
    }
}

/// Whether `text` matches `pattern`, where `*` is any run of characters and `?` exactly one;
/// case counts.
fn wildcard(pattern: &str, text: &str) -> bool {
    let (p, t): (Vec<char>, Vec<char>) = (pattern.chars().collect(), text.chars().collect());
    let (mut i, mut j) = (0, 0);
    // The last `*` and how much text it has taken, to give it one more on a mismatch.
    let mut star: Option<(usize, usize)> = None;
    while j < t.len() {
        if i < p.len() && p[i] == '*' {
            star = Some((i, j));
            i += 1;
        } else if i < p.len() && (p[i] == '?' || p[i] == t[j]) {
            i += 1;
            j += 1;
        } else if let Some((s, took)) = star {
            star = Some((s, took + 1));
            i = s + 1;
            j = took + 1;
        } else {
            return false;
        }
    }
    p[i..].iter().all(|c| *c == '*')
}

/// A choice's name as its first column shows it.
fn name_of(c: &Choice) -> &str {
    c.cells.first().unwrap_or(&c.label)
}

/// The family of a flavor: the first whose patterns match its name.
fn family_of(families: &[FlavorFamily], c: &Choice) -> Option<usize> {
    families
        .iter()
        .position(|f| f.patterns.iter().any(|p| wildcard(p, name_of(c))))
}

/// The *VCPUs* chips: what each says and the counts it keeps.
const VCPU_RANGES: [(&str, i64, i64); 4] = [("1–2", 0, 2), ("3–8", 3, 8), ("9–16", 9, 16), ("17+", 17, i64::MAX)];

/// The *VCPUs* range a flavor falls in.
fn vcpu_range(c: &Choice) -> Option<usize> {
    let n = c.facts.vcpus?;
    VCPU_RANGES.iter().position(|(_, lo, hi)| (*lo..=*hi).contains(&n))
}

/// The indices of the chips that have at least one flavor, in chip order.
fn present(list: &[Choice], of: impl Fn(&Choice) -> Option<usize>) -> Vec<usize> {
    let mut found: Vec<usize> = list.iter().filter_map(of).collect();
    found.sort_unstable();
    found.dedup();
    found
}

/// Whether every word of `query` is in the choice's label or cells (case-insensitive): the
/// *Available* table's filter.
fn matches(c: &Choice, query: &str) -> bool {
    let tags: Vec<&str> = c.tags.iter().map(|(_, v)| v.as_str()).collect();
    let hay = format!("{} {} {}", c.label, c.cells.join(" "), tags.join(" ")).to_lowercase();
    query.split_whitespace().all(|t| hay.contains(&t.to_lowercase()))
}

/// Whether a set's rows expand to show their [`Choice::details`], a security group's rules.
fn expands(set: Option<ChoiceSet>) -> bool {
    matches!(set, Some(ChoiceSet::SecurityGroups | ChoiceSet::SecurityGroupIds))
}

/// The element ID of the rules row of the choice `value` in the pick `list` (no spaces, as
/// `aria-controls` takes a list of IDs).
fn rules_id(list: &str, value: &str) -> String {
    format!("{list}-rules-{}", value.replace(char::is_whitespace, "-"))
}

/// The button beside a row's name that shows or hides its rules; `open` holds the values of
/// the expanded rows. It never picks the row.
fn expander(open: RwSignal<HashSet<String>>, list: &str, value: String, name: String) -> AnyView {
    let i18n = use_i18n();
    let controls = rules_id(list, &value);
    let value = StoredValue::new(value);
    let expanded = move || open.with(|o| value.with_value(|v| o.contains(v)));
    view! {
        <button type="button" class="pick-expand" aria-expanded=move || expanded().to_string() aria-controls=controls
            aria-label=move || format!("{}: {name}", i18n.t(K::ShowRules)) title=move || i18n.t(K::ShowRules)
            on:click=move |ev| {
                ev.stop_propagation();
                open.update(|o| {
                    let v = value.get_value();
                    if !o.remove(&v) {
                        o.insert(v);
                    }
                });
            }>
            <svg aria-hidden="true" viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2.5"><path d="m6 9 6 6 6-6"></path></svg>
        </button>
    }
    .into_any()
}

/// The row under a choice with its rules, hidden until [`expander`] opens it. `lead` adds an
/// empty cell under a mark column; `span` is the number of cells the rules take.
fn rules_row(
    open: RwSignal<HashSet<String>>,
    list: &str,
    value: String,
    rules: Vec<String>,
    lead: bool,
    span: usize,
) -> AnyView {
    let i18n = use_i18n();
    let id = rules_id(list, &value);
    view! {
        <tr class="pick-rules" id=id hidden=move || !open.with(|o| o.contains(&value))>
            {lead.then(|| view! { <td></td> })}
            <td colspan=span.to_string()>
                {if rules.is_empty() {
                    view! { <span class="muted">{move || i18n.t(K::NoRules)}</span> }.into_any()
                } else {
                    view! { <ul class="plain mono">{rules.into_iter().map(|r| view! { <li>{r}</li> }).collect_view()}</ul> }.into_any()
                }}
            </td>
        </tr>
    }
    .into_any()
}

/// Horizon's *Allocated* / *Available* pair for a `Kind::Pick` field: allocated rows on top (with
/// up/down arrows when `multi`), the filterable available rows under them, blocked rows greyed
/// with their reason. The value is the comma-separated allocated IDs.
#[component]
pub fn PickTable(
    #[prop(into)] id: String,
    multi: bool,
    /// `None` while loading.
    #[prop(into)]
    options: Signal<Option<Vec<Choice>>>,
    #[prop(into)] set: Signal<Option<ChoiceSet>>,
    #[prop(into)] value: Signal<String>,
    on_change: Callback<String>,
    /// Why an option cannot be allocated, if it cannot.
    blocked: Callback<Choice, Option<String>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let query = RwSignal::new(String::new());
    let open = RwSignal::new(HashSet::new());
    let list_id = StoredValue::new(id.clone());
    let cols = move || columns(set.get());
    let cells = move |c: &Choice, n: usize| -> Vec<String> {
        if c.cells.len() == n {
            c.cells.clone()
        } else {
            std::iter::once(c.label.clone())
                .chain(std::iter::repeat_n(String::new(), n.saturating_sub(1)))
                .collect()
        }
    };
    let header = move || {
        view! {
            <thead><tr>
                {cols().into_iter().map(|(k, _)| view! { <th scope="col">{move || i18n.t(k)}</th> }).collect_view()}
                <th class="pick-act"><span class="sr-only">{move || i18n.t(K::Actions)}</span></th>
            </tr></thead>
        }
    };
    let rules_of = move |c: &Choice| {
        expands(set.get()).then(|| {
            let span = cols().len() + 1;
            list_id.with_value(|list| rules_row(open, list, c.value.clone(), c.details.clone(), false, span))
        })
    };
    let row_cells = move |c: &Choice| {
        let l = i18n.lang();
        let rules = expands(set.get()).then(|| (c.value.clone(), c.label.clone()));
        let fmts: Vec<Fmt> = cols().into_iter().map(|(_, f)| f).collect();
        cells(c, fmts.len())
            .into_iter()
            .zip(fmts)
            .enumerate()
            .map(|(i, (raw, f))| {
                let text = cell(l, f, &raw);
                if i == 0 {
                    let toggle = rules
                        .clone()
                        .map(|(v, name)| list_id.with_value(|list| expander(open, list, v, name)));
                    view! { <td class="strong">{text}<ImagePills pills=c.tags.clone()/>{toggle}</td> }.into_any()
                } else {
                    view! { <td>{text}</td> }.into_any()
                }
            })
            .collect_view()
    };

    let allocated = move || {
        let list = options.get().unwrap_or_default();
        selected(&value.get())
            .into_iter()
            .filter_map(|v| list.iter().find(|c| c.value == v).cloned())
            .collect::<Vec<_>>()
    };
    let available = move || {
        let chosen = selected(&value.get());
        let q = query.get();
        options
            .get()
            .unwrap_or_default()
            .into_iter()
            .filter(|c| !chosen.contains(&c.value) && matches(c, &q))
            .collect::<Vec<_>>()
    };
    let total_available = move || {
        let chosen = selected(&value.get());
        options
            .get()
            .map(|l| l.iter().filter(|c| !chosen.contains(&c.value)).count())
    };

    view! {
        <div class="pick" id=id>
            <h4 class="pick-title">{move || i18n.t(K::Allocated)} <span class="badge">{move || allocated().len()}</span></h4>
            <div class="pick-scroll">
                <table class="pick-table">
                    {header}
                    <tbody>
                        {move || {
                            let rows = allocated();
                            if rows.is_empty() {
                                let none = options.get().is_some_and(|l| l.is_empty());
                                let hint = if none { K::NothingToChoose } else if multi { K::SelectManyHint } else { K::SelectOneHint };
                                return view! { <tr><td class="pick-hint" colspan="99">{i18n.t(hint)}</td></tr> }.into_any();
                            }
                            rows.into_iter().enumerate().map(|(i, c)| {
                                let (v1, v2, label) = (c.value.clone(), c.value.clone(), c.label.clone());
                                let rules = rules_of(&c);
                                view! {
                                    <tr class="pick-chosen" data-value=c.value.clone()>
                                        {row_cells(&c)}
                                        <td class="pick-act">
                                            {(multi && i > 0).then(|| view! {
                                                <button type="button" class="btn btn-sm btn-icon" title=move || i18n.t(K::MoveUp)
                                                    aria-label=format!("{}: {}", i18n.t(K::MoveUp), label)
                                                    on:click=move |_| on_change.run(move_up(&value.get_untracked(), &v1))>"↑"</button>
                                            })}
                                            <button type="button" class="btn btn-sm btn-icon" title=move || i18n.t(K::Deallocate)
                                                aria-label=format!("{}: {}", i18n.t(K::Deallocate), c.label)
                                                on:click=move |_| on_change.run(deallocate(&value.get_untracked(), &v2))>"↓"</button>
                                        </td>
                                    </tr>
                                    {rules}
                                }
                            }).collect_view().into_any()
                        }}
                    </tbody>
                </table>
            </div>
            <div class="pick-bar">
                <h4 class="pick-title">{move || i18n.t(K::Available)} " "
                    <span class="badge">{move || total_available().map(|n| n.to_string()).unwrap_or_else(|| "…".into())}</span>
                </h4>
                <input type="search" class="pick-filter" placeholder=move || i18n.t(K::FilterPlaceholder)
                    aria-label=move || i18n.t(K::FilterPlaceholder)
                    prop:value=move || query.get() on:input=move |ev| query.set(event_target_value(&ev))/>
            </div>
            <div class="pick-scroll">
                <table class="pick-table">
                    {header}
                    <tbody>
                        {move || match options.get() {
                            None => view! { <tr><td class="pick-hint" colspan="99">{i18n.t(K::LoadingChoices)}</td></tr> }.into_any(),
                            Some(list) => {
                                let rows = available();
                                if rows.is_empty() {
                                    let hint = available_hint(list.len(), total_available().unwrap_or(0));
                                    return view! { <tr><td class="pick-hint" colspan="99">{i18n.t(hint)}</td></tr> }.into_any();
                                }
                                rows.into_iter().map(|c| {
                                    let why = blocked.run(c.clone());
                                    let v = c.value.clone();
                                    let label = c.label.clone();
                                    let rules = rules_of(&c);
                                    view! {
                                        <tr class:pick-blocked=why.is_some() data-value=c.value.clone() title=why.clone()>
                                            {row_cells(&c)}
                                            <td class="pick-act">
                                                {why.clone().map(|w| view! { <span class="pick-warn" title=w.clone() aria-label=w>"⚠"</span> })}
                                                <button type="button" class="btn btn-sm btn-icon" disabled=why.is_some()
                                                    title=move || i18n.t(K::Allocate)
                                                    aria-label=format!("{}: {}", i18n.t(K::Allocate), label)
                                                    on:click=move |_| on_change.run(allocate(&value.get_untracked(), &v, multi))>"↑"</button>
                                            </td>
                                        </tr>
                                        {rules}
                                    }
                                }).collect_view().into_any()
                            }
                        }}
                    </tbody>
                </table>
            </div>
        </div>
    }
}

/// One list with a search instead of the two tables: radios for a single pick, check boxes for
/// several, whose picked rows also show above as numbered chips, dragged (or moved with the
/// arrow keys) into order. Picked rows stay listed whatever the filters say. With `families`
/// (the flavor list), *Family* and *VCPUs* chips narrow it too.
#[component]
pub fn PickList(
    #[prop(into)] id: String,
    multi: bool,
    /// `None` while loading.
    options: Signal<Option<Vec<Choice>>>,
    set: Signal<Option<ChoiceSet>>,
    value: Signal<String>,
    on_change: Callback<String>,
    /// Why an option cannot be picked, if it cannot.
    blocked: Callback<Choice, Option<String>>,
    required: bool,
    /// What the row that picks nothing says (an optional single pick).
    none_label: Option<String>,
    families: Option<Vec<FlavorFamily>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let query = RwSignal::new(String::new());
    // The chosen family and VCPU range, by index; empty is *All*.
    let family = RwSignal::new(String::new());
    let vcpus = RwSignal::new(String::new());
    let list = Memo::new(move |_| options.get());
    let chosen = Memo::new(move |_| selected(&value.get()));
    // Another boot source lists other things: a search for the last one means nothing there.
    Effect::new(move |before: Option<Option<ChoiceSet>>| {
        let now = set.get();
        if before.is_some_and(|b| b != now) {
            query.set(String::new());
        }
        now
    });
    let filtered = families.is_some();
    let families = StoredValue::new(families.unwrap_or_default());
    let shown = Memo::new(move |_| {
        let (q, fam, cpu) = (query.get(), family.get(), vcpus.get());
        let (fam, cpu) = (fam.parse::<usize>().ok(), cpu.parse::<usize>().ok());
        let kind = set.get();
        chosen.with(|chosen| {
            list.get()
                .unwrap_or_default()
                .into_iter()
                .filter(|c| {
                    chosen.contains(&c.value)
                        || (matches(c, &q)
                            && fam.is_none_or(|f| families.with_value(|all| family_of(all, c)) == Some(f))
                            && cpu.is_none_or(|r| vcpu_range(c) == Some(r)))
                })
                .map(|c| (kind, c))
                .collect::<Vec<_>>()
        })
    });
    let total = move || list.with(|l| l.as_ref().map_or(0, Vec::len));
    let chips = move |label: K, group: &'static str, value: RwSignal<String>, found: Signal<Vec<(usize, String)>>| {
        let label_id = StoredValue::new(format!("{group}-label"));
        let options = Signal::derive(move || {
            Some(
                found
                    .get()
                    .into_iter()
                    .map(|(i, n)| Choice::new(i.to_string(), n))
                    .collect::<Vec<_>>(),
            )
        });
        let some = Memo::new(move |_| !found.get().is_empty());
        move || {
            some.get().then(|| {
                view! {
                    <div class="facet">
                        <span class="facet-label" id=label_id.get_value()>{move || i18n.t(label)}</span>
                        <Radios id=group labelled_by=label_id.get_value() style=RadioStyle::Chips options=options
                            value=value.into() empty_label=Some(i18n.t(K::FacetAll).to_string()) required=false
                            on_change=Callback::new(move |v: String| value.set(v))/>
                    </div>
                }
            })
        }
    };
    let facets = filtered.then(|| {
        let by_family = Signal::derive(move || {
            let l = list.get().unwrap_or_default();
            families.with_value(|all| {
                present(&l, |c| family_of(all, c))
                    .into_iter()
                    .map(|i| (i, all[i].name.clone()))
                    .collect::<Vec<_>>()
            })
        });
        let by_vcpus = Signal::derive(move || {
            let found = present(&list.get().unwrap_or_default(), vcpu_range);
            // One range alone narrows nothing.
            if found.len() < 2 {
                return Vec::new();
            }
            found.into_iter().map(|i| (i, VCPU_RANGES[i].0.to_string())).collect()
        });
        view! {
            <div class="facets">
                {chips(K::FlavorFamily, "flavor-family", family, by_family)}
                {chips(K::Vcpus, "flavor-vcpus", vcpus, by_vcpus)}
            </div>
        }
    });
    // Which rows show their rules: kept here, so filtering leaves them as they are.
    let open = RwSignal::new(HashSet::new());
    let list_id = StoredValue::new(id.clone());
    let order = multi.then(|| view! { <OrderBar list=list value=value on_change=on_change/> });
    let radio_name = format!("{id}-pick");
    // Built when the options arrive, so kept as its texts, not as a view.
    let none_row = (!multi && !required).then(|| {
        let name = StoredValue::new(radio_name.clone());
        let label = StoredValue::new(none_label.unwrap_or_else(|| i18n.t(K::NoneOption).to_string()));
        move || {
            let on = move || chosen.with(Vec::is_empty);
            let clear = move || on_change.run(String::new());
            view! {
                <tr class:picked=on on:click=move |_| clear()>
                    <td class="pick-mark">
                        <input type="radio" name=name.get_value() aria-label=label.get_value() prop:checked=on on:change=move |_| clear()/>
                    </td>
                    <td class="strong">{label.get_value()}</td>
                    {move || (1..columns(set.get()).len()).map(|_| view! { <td class="muted">"—"</td> }).collect_view()}
                </tr>
            }
        }
    });
    let row = move |kind: Option<ChoiceSet>, c: Choice| {
        let v = StoredValue::new(c.value.clone());
        let on = move || chosen.with(|s| v.with_value(|v| s.contains(v)));
        let choice = StoredValue::new(c.clone());
        let why = Memo::new(move |_| blocked.run(choice.get_value()));
        let off = move || !on() && why.with(Option::is_some);
        let pick = move |yes: bool| {
            let (old, v) = (value.get_untracked(), v.get_value());
            on_change.run(if yes {
                allocate(&old, &v, multi)
            } else {
                deallocate(&old, &v)
            });
        };
        let fmts: Vec<Fmt> = columns(kind).into_iter().map(|(_, f)| f).collect();
        let raw = if c.cells.len() == fmts.len() {
            c.cells.clone()
        } else {
            std::iter::once(c.label.clone())
                .chain(std::iter::repeat_n(String::new(), fmts.len().saturating_sub(1)))
                .collect()
        };
        let tags = c.tags.clone();
        let hosts = kind == Some(ChoiceSet::AllComputeHosts);
        let span = fmts.len();
        let rules = expands(kind)
            .then(|| list_id.with_value(|list| rules_row(open, list, c.value.clone(), c.details.clone(), true, span)));
        let toggle_of = expands(kind).then(|| (c.value.clone(), c.label.clone()));
        let cells = raw
            .into_iter()
            .zip(fmts)
            .enumerate()
            .map(|(i, (raw, f))| {
                let toggle = toggle_of
                    .clone()
                    .filter(|_| i == 0)
                    .map(|(v, name)| list_id.with_value(|list| expander(open, list, v, name)));
                let text = move || cell(i18n.lang(), f, &raw);
                if i == 0 {
                    view! {
                        <td class="strong">{text}{if hosts {
                                host_pills(tags.clone()).into_any()
                            } else {
                                view! { <ImagePills pills=tags.clone()/> }.into_any()
                            }}
                            {toggle}
                            {move || why.get().map(|w| view! { <small class="pick-why">{w}</small> })}
                        </td>
                    }
                    .into_any()
                } else {
                    view! { <td>{text}</td> }.into_any()
                }
            })
            .collect_view();
        view! {
            <tr data-value=c.value.clone() class:picked=on class:pick-blocked=move || why.with(Option::is_some)
                on:click=move |ev| {
                    // A click on the control itself arrives as its `change`.
                    if !is_input(&ev) && !off() {
                        pick(!multi || !on());
                    }
                }>
                <td class="pick-mark">
                    <input type=if multi { "checkbox" } else { "radio" } name=radio_name.clone() aria-label=c.label.clone()
                        prop:checked=on disabled=off on:change=move |ev| pick(event_target_checked(&ev))/>
                </td>
                {cells}
            </tr>
            {rules}
        }
    };
    let row = StoredValue::new(row);
    // Loaded and empty: a note says so, instead of a search over nothing.
    let nothing = move || list.with(|l| l.as_ref().is_some_and(Vec::is_empty));
    view! {
        <div class="pick-list" id=id class:nothing=nothing>
            {move || nothing().then(|| view! { <p class="pick-empty">{i18n.t(K::NothingToChoose)}</p> })}
            {order}
            <div class="pick-tools">
                <input type="search" class="pick-filter" placeholder=move || i18n.t(K::FilterPlaceholder)
                    aria-label=move || i18n.t(K::FilterPlaceholder)
                    prop:value=move || query.get() on:input=move |ev| query.set(event_target_value(&ev))/>
                <small class="muted" aria-live="polite">{move || {
                    if list.with(Option::is_none) {
                        String::new()
                    } else if multi {
                        selected_of(i18n.lang(), chosen.with(Vec::len), total())
                    } else {
                        list_count(i18n.lang(), shown.with(Vec::len), total())
                    }
                }}</small>
            </div>
            {facets}
            <div class="pick-scroll">
                <table class="pick-table">
                    <thead><tr>
                        <th class="pick-mark"><span class="sr-only">{move || i18n.t(K::PickColumn)}</span></th>
                        {move || columns(set.get()).into_iter().map(|(k, _)| view! { <th scope="col">{move || i18n.t(k)}</th> }).collect_view()}
                    </tr></thead>
                    <tbody>
                        {move || none_row.filter(|_| total() > 0).map(|row| row())}
                        <For each=move || shown.get() key=|(kind, c)| (*kind, c.value.clone())
                            children=move |(kind, c)| row.with_value(|row| row(kind, c))/>
                        {move || {
                            let hint = match list.with(Option::is_none) {
                                true => K::LoadingChoices,
                                false if shown.with(Vec::is_empty) => K::NoMatches,
                                false => return None,
                            };
                            Some(view! { <tr><td class="pick-hint" colspan="99">{i18n.t(hint)}</td></tr> })
                        }}
                    </tbody>
                </table>
            </div>
        </div>
    }
}

/// A compute host's *Disabled* and *Down* marks, from its choice's tags
/// (`mapping::compute_host_choices`).
fn host_pills(tags: Vec<(String, String)>) -> impl IntoView {
    let i18n = use_i18n();
    tags.into_iter()
        .map(|(_, v)| {
            let (tone, label) = if v == "down" {
                (Tone::Err, K::Down)
            } else {
                (Tone::Warn, K::Disabled)
            };
            view! { <span class="host-pill">{move || view! { <Pill tone=tone label=i18n.t(label)/> }}</span> }
        })
        .collect_view()
}

/// Whether a click landed on a form control.
fn is_input(ev: &leptos::ev::MouseEvent) -> bool {
    #[cfg(feature = "hydrate")]
    {
        use wasm_bindgen::JsCast;
        ev.target()
            .is_some_and(|t| t.dyn_ref::<web_sys::HtmlInputElement>().is_some())
    }
    #[cfg(not(feature = "hydrate"))]
    {
        let _ = ev;
        false
    }
}

/// The picked rows of a [`PickList`] as numbered chips: dragged with a pointer (mouse or finger)
/// or moved with the arrow keys; *Delete* drops one.
#[component]
fn OrderBar(list: Memo<Option<Vec<Choice>>>, value: Signal<String>, on_change: Callback<String>) -> impl IntoView {
    let i18n = use_i18n();
    let bar = NodeRef::<leptos::html::Div>::new();
    // The chip in hand, and the one it was last moved onto: a move changes what lies under the
    // pointer, which must not move it straight back.
    let drag = RwSignal::new(None::<String>);
    let last = StoredValue::new(None::<String>);
    let picked = Memo::new(move |_| {
        let all = list.get().unwrap_or_default();
        selected(&value.get())
            .into_iter()
            .filter_map(|v| all.iter().find(|c| c.value == v).map(|c| (v, name_of(c).to_string())))
            .collect::<Vec<_>>()
    });
    let drop_it = move || {
        drag.set(None);
        last.set_value(None);
    };
    view! {
        <div class="order-bar" node_ref=bar role="group" aria-label=move || i18n.t(K::SelectedInOrder)
            on:pointermove=move |ev: leptos::ev::PointerEvent| {
                let Some(id) = drag.get_untracked() else { return };
                let over = chip_at(ev.client_x(), ev.client_y());
                match over {
                    Some(over) if over != id => {
                        if last.get_value().as_ref() != Some(&over) {
                            last.set_value(Some(over.clone()));
                            on_change.run(move_to(&value.get_untracked(), &id, &over));
                        }
                    }
                    _ => last.set_value(None),
                }
            }
            on:pointerup=move |_| drop_it()
            on:pointercancel=move |_| drop_it()
            on:lostpointercapture=move |_| drop_it()>
            {move || picked.with(Vec::is_empty).then(|| view! { <small class="muted">{i18n.t(K::NothingSelected)}</small> })}
            <For each=move || picked.get() key=|(v, _)| v.clone() children=move |(v, name)| {
                let id = StoredValue::new(v.clone());
                let number = move || picked.with(|p| id.with_value(|id| p.iter().position(|(v, _)| v == id).map_or(0, |i| i + 1)));
                view! {
                    <button type="button" class="order-chip" data-chip=v class:dragging=move || drag.with(|d| id.with_value(|id| d.as_ref() == Some(id)))
                        title=move || i18n.t(K::DragToReorder)
                        on:pointerdown=move |ev: leptos::ev::PointerEvent| {
                            if ev.button() != 0 {
                                return;
                            }
                            ev.prevent_default();
                            capture(bar, ev.pointer_id());
                            drag.set(Some(id.get_value()));
                        }
                        on:keydown=move |ev| {
                            let old = value.get_untracked();
                            let new = match ev.key().as_str() {
                                "ArrowLeft" | "ArrowUp" => nudge(&old, &id.get_value(), -1),
                                "ArrowRight" | "ArrowDown" => nudge(&old, &id.get_value(), 1),
                                "Delete" | "Backspace" => deallocate(&old, &id.get_value()),
                                _ => return,
                            };
                            ev.prevent_default();
                            on_change.run(new);
                            // Moving the node drops the focus: take it back.
                            let id = id.get_value();
                            request_animation_frame(move || focus_chip(bar, &id));
                        }>
                        <span class="order-n">{number}</span>{name}
                    </button>
                }
            }/>
        </div>
    }
}

/// Sends the pointer's later events to the order bar, wherever it goes.
fn capture(bar: NodeRef<leptos::html::Div>, pointer: i32) {
    #[cfg(feature = "hydrate")]
    if let Some(el) = bar.get_untracked() {
        let _ = el.set_pointer_capture(pointer);
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = (bar, pointer);
}

/// The value of the order chip under a point of the window.
fn chip_at(x: i32, y: i32) -> Option<String> {
    #[cfg(feature = "hydrate")]
    {
        web_sys::window()?
            .document()?
            .element_from_point(x as f32, y as f32)?
            .closest("[data-chip]")
            .ok()??
            .get_attribute("data-chip")
    }
    #[cfg(not(feature = "hydrate"))]
    {
        let _ = (x, y);
        None
    }
}

/// Focuses the bar's chip for `id`.
fn focus_chip(bar: NodeRef<leptos::html::Div>, id: &str) {
    #[cfg(feature = "hydrate")]
    {
        use wasm_bindgen::JsCast;
        let Some(chips) = bar
            .get_untracked()
            .and_then(|b| b.query_selector_all("[data-chip]").ok())
        else {
            return;
        };
        for i in 0..chips.length() {
            let Some(el) = chips.item(i).and_then(|n| n.dyn_into::<web_sys::HtmlElement>().ok()) else {
                continue;
            };
            if el.get_attribute("data-chip").as_deref() == Some(id) {
                let _ = el.focus();
            }
        }
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = (bar, id);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chips_move_onto_each_other_and_by_one() {
        assert_eq!(move_to("a,b,c", "a", "c"), "b,c,a");
        assert_eq!(move_to("a,b,c", "c", "a"), "c,a,b");
        assert_eq!(move_to("a,b,c", "a", "zz"), "a,b,c");
        assert_eq!(nudge("a,b,c", "b", -1), "b,a,c");
        assert_eq!(nudge("a,b,c", "b", 1), "a,c,b");
        assert_eq!(nudge("a,b,c", "a", -1), "a,b,c");
        assert_eq!(nudge("a,b,c", "c", 1), "a,b,c");
    }

    #[test]
    fn wildcards_match_whole_names() {
        assert!(wildcard("C?.*", "C1.2-4") && !wildcard("C?.*", "CP3.8-16"));
        assert!(wildcard("CP*", "CP3.8-16") && !wildcard("CP*", "cp3"), "case counts");
        assert!(wildcard("*-16", "CP3.8-16") && !wildcard("*-1", "CP3.8-16"));
        assert!(wildcard("*a*b", "xxaxxbxb"));
        assert!(wildcard("m1", "m1") && !wildcard("m1", "m1.small") && !wildcard("?", ""));
    }

    #[test]
    fn flavors_fall_in_the_first_matching_family_and_a_vcpu_range() {
        let family = |name: &str, patterns: &[&str]| FlavorFamily {
            name: name.into(),
            patterns: patterns.iter().map(|p| p.to_string()).collect(),
        };
        let families = [
            family("C", &["C?.*", "CP*"]),
            family("G", &["GH*"]),
            family("Any C", &["C*"]),
        ];
        let flavor = |name: &str, vcpus: i64| Choice {
            value: name.into(),
            label: format!("{name} (spec)"),
            cells: vec![name.into()],
            facts: crate::model::Facts {
                vcpus: Some(vcpus),
                ..Default::default()
            },
            ..Default::default()
        };
        let list = [flavor("CP3.8-16", 8), flavor("C1.1-2", 1), flavor("X1", 64)];
        assert_eq!(family_of(&families, &list[0]), Some(0), "the first match wins");
        assert_eq!(family_of(&families, &list[2]), None, "only under All");
        assert_eq!(
            present(&list, |c| family_of(&families, c)),
            [0],
            "no chip without a flavor"
        );
        assert_eq!(present(&list, vcpu_range), [0, 1, 3]);
        assert_eq!(vcpu_range(&flavor("x", 2)), Some(0));
        assert_eq!(vcpu_range(&flavor("x", 3)), Some(1));
        assert_eq!(vcpu_range(&flavor("x", 17)), Some(3));
    }

    #[test]
    fn the_filter_matches_pill_values() {
        let c = Choice {
            tags: vec![("os_type".into(), "Windows".into())],
            ..Choice::new("i", "Server image")
        };
        assert!(matches(&c, "windows") && matches(&c, "server win"));
        assert!(!matches(&c, "os_type"), "the key is not text of the row");
    }

    #[test]
    fn single_pick_replaces_and_multi_appends_once() {
        assert_eq!(allocate("a", "b", false), "b");
        assert_eq!(allocate("a", "b", true), "a,b");
        assert_eq!(allocate("a,b", "a", true), "a,b");
        assert_eq!(allocate("", "a", true), "a");
    }

    #[test]
    fn remove_and_reorder_keep_the_rest_in_order() {
        assert_eq!(deallocate("a,b,c", "b"), "a,c");
        assert_eq!(move_up("a,b,c", "c"), "a,c,b");
        assert_eq!(move_up("a,b,c", "a"), "a,b,c");
        assert_eq!(selected(" a, ,b "), vec!["a", "b"]);
    }

    #[test]
    fn cells_are_localised_by_column_format() {
        assert_eq!(cell(Lang::EnUs, Fmt::YesNo, "true"), "Yes");
        assert_eq!(cell(Lang::EsEs, Fmt::UpDown, "false"), "Inactivo");
        assert_eq!(cell(Lang::EnUs, Fmt::Text, ""), "-");
        assert_eq!(columns(Some(ChoiceSet::Flavors)).len(), 7);
        assert_eq!(
            (
                cell(Lang::EsEs, Fmt::Device, "instance"),
                cell(Lang::EnUs, Fmt::Device, "router")
            ),
            ("Instancia".into(), "Router".into())
        );
        assert_eq!(
            columns(Some(ChoiceSet::FirewallPorts)).len(),
            4,
            "one per cell of mapping::firewall_port_choices"
        );
        assert_eq!(
            columns(Some(ChoiceSet::FirewallRules)).len(),
            3,
            "one per cell of mapping::firewall_rule_choices"
        );
        assert_eq!(
            (
                cell(Lang::EsEs, Fmt::FwAction, "deny"),
                cell(Lang::EnUs, Fmt::FwAction, "allow")
            ),
            ("Denegar".into(), "Allow".into())
        );
        assert_eq!(
            (
                cell(Lang::EsEs, Fmt::Protocol, ""),
                cell(Lang::EnUs, Fmt::Protocol, "icmp")
            ),
            ("Cualquiera".into(), "ICMP".into())
        );
    }

    #[test]
    fn an_empty_available_table_says_why() {
        assert_eq!(
            available_hint(0, 0),
            K::NothingToChoose,
            "e.g. no router or instance ports for a firewall group"
        );
        assert_eq!(available_hint(3, 0), K::AllAllocated);
        assert_eq!(available_hint(3, 2), K::NoMatches, "the filter hides them");
    }

    #[test]
    fn filter_looks_at_every_cell() {
        let c = Choice {
            value: "f".into(),
            label: "C3.1-2".into(),
            cells: vec!["C3.1-2".into(), "1".into(), "2 GB".into()],
            ..Default::default()
        };
        assert!(matches(&c, "c3 2 gb"));
        assert!(!matches(&c, "a3"));
    }
}
