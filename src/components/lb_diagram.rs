//! *Create Load Balancer*'s diagram over its steps (roadmap 173): the way from the clients
//! through the VIP, listener and pool to the members and their monitor, filled in with what the
//! form holds. A box opens its step. [`diagram`], which decides what each box says, is pure, so
//! it is unit-tested.

use leptos::prelude::*;

use crate::components::dialog::{Sets, Vals};
use crate::components::mistica_icons::{self as mistica, MisticaIcon};
use crate::i18n::{K, Lang, t, use_i18n};
use crate::model::{ChoiceSet, MemberRow, pool_protocol_for};

/// How many members a box lists before *+n more*.
const SHOWN_MEMBERS: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Will be created.
    Set,
    /// Will be created with nothing in it (a pool without members).
    Empty,
    /// Switched off: not created.
    Off,
}

/// One line of a box; `missing`: a required value not chosen yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub text: String,
    pub missing: bool,
}

/// One box of the diagram.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    /// The wizard step the box stands for, and whether the stepper lets it be opened.
    pub step: usize,
    pub open: bool,
    pub kind: String,
    pub title: String,
    pub lines: Vec<Line>,
    pub state: State,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagram {
    pub load_balancer: Part,
    pub listener: Part,
    pub pool: Part,
    pub members: Part,
    pub monitor: Part,
    /// The protocol between pool and members; empty without a pool.
    pub backend: String,
}

/// The boxes for the form's values `v`, with the labels of the choices in `sets`. The parts
/// switched off follow the wizard's steps: no pool without a listener, no members or monitor
/// without a pool.
pub fn diagram(v: &Vals, sets: &Sets, lang: Lang) -> Diagram {
    let val = |k: &str| v.get(k).map(|s| s.trim()).unwrap_or_default();
    let on = |k: &str| val(k) == "true";
    let tr = |k| t(lang, k).to_string();
    let with = |k, x: &str| t(lang, k).replace("{}", x);
    let line = |text: String| Line { text, missing: false };
    let label = |set: ChoiceSet, value: &str| {
        sets.get(&set)
            .and_then(|c| c.iter().find(|c| c.value == value))
            .map_or_else(|| value.to_string(), |c| c.label.clone())
    };
    let named = |k: &str| match val(k) {
        "" => tr(K::Unnamed),
        name => name.to_string(),
    };
    let or_unknown = |k: &str| match val(k) {
        "" => "?".to_string(),
        x => x.to_string(),
    };
    let has_listener = on("with_listener");
    let has_pool = has_listener && on("with_pool");
    let has_monitor = has_pool && on("with_monitor");
    let off = |step, open, kind: K| Part {
        step,
        open,
        kind: tr(kind),
        title: tr(K::NotCreated),
        lines: vec![],
        state: State::Off,
    };

    let mut lines = vec![match val("vip_subnet") {
        "" => Line {
            text: tr(K::ChooseSubnet),
            missing: true,
        },
        id => line(label(ChoiceSet::LbVipSubnets, id)),
    }];
    lines.push(line(match val("vip_address") {
        "" => tr(K::IpNextFree),
        ip => ip.to_string(),
    }));
    let placement: Vec<String> = [
        ("flavor", ChoiceSet::LbFlavors),
        ("lb_az", ChoiceSet::LbAvailabilityZones),
    ]
    .into_iter()
    .filter(|(k, _)| !val(k).is_empty())
    .map(|(k, set)| label(set, val(k)))
    .collect();
    if !placement.is_empty() {
        lines.push(line(placement.join(" · ")));
    }
    let load_balancer = Part {
        step: 0,
        open: true,
        kind: tr(K::LbDiagramVip),
        title: named("name"),
        lines,
        state: State::Set,
    };

    let protocol = val("listener_protocol");
    let listener = if has_listener {
        let mut lines = vec![];
        if !val("listener_name").is_empty() {
            lines.push(line(val("listener_name").to_string()));
        }
        if !val("connection_limit").is_empty() {
            lines.push(line(with(K::MaxConnections, val("connection_limit"))));
        }
        let advanced = [
            "timeout_client_data",
            "timeout_tcp_inspect",
            "timeout_member_connect",
            "timeout_member_data",
            "insert_headers",
            "allowed_cidrs",
            "listener_ciphers",
        ];
        if on("lb_advanced") && advanced.iter().any(|k| !val(k).is_empty()) {
            lines.push(line(tr(K::AdvancedOptionsSet)));
        }
        Part {
            step: 1,
            open: true,
            kind: tr(K::Listener),
            title: format!("{protocol} : {}", or_unknown("listener_port")),
            lines,
            state: State::Set,
        }
    } else {
        Part {
            lines: vec![line(tr(K::NothingAccepted))],
            ..off(1, true, K::Listener)
        }
    };

    let pool = if has_pool {
        let mut lines = vec![line(val("algorithm").to_string())];
        if !val("persistence").is_empty() {
            lines.push(line(with(K::StickyBy, val("persistence"))));
        }
        if on("tls_enabled") {
            lines.push(line(tr(K::TlsToMembers)));
        }
        Part {
            step: 2,
            open: true,
            kind: tr(K::Pool),
            title: named("pool_name"),
            lines,
            state: State::Set,
        }
    } else {
        off(2, has_listener, K::Pool)
    };

    let members = if has_pool {
        let rows: Vec<MemberRow> = serde_json::from_str(val("members")).unwrap_or_default();
        let mut lines: Vec<Line> = rows
            .iter()
            .take(SHOWN_MEMBERS)
            .map(|m| {
                let address = match m.address.trim() {
                    "" => tr(K::NoAddress),
                    // An IPv6 address takes brackets before a port.
                    a if a.contains(':') => format!("[{a}]"),
                    a => a.to_string(),
                };
                let port = match m.port.trim() {
                    "" => "?",
                    p => p,
                };
                line(format!("{address}:{port}"))
            })
            .collect();
        if rows.len() > SHOWN_MEMBERS {
            lines.push(line(with(K::MoreCount, &(rows.len() - SHOWN_MEMBERS).to_string())));
        }
        Part {
            step: 3,
            open: true,
            kind: format!("{} ({})", t(lang, K::Members), rows.len()),
            title: if rows.is_empty() { tr(K::NoneYet) } else { String::new() },
            lines,
            state: if rows.is_empty() { State::Empty } else { State::Set },
        }
    } else {
        off(3, false, K::Members)
    };

    let monitor = if has_monitor {
        let kind = val("monitor_type");
        let path = val("url_path");
        Part {
            step: 4,
            open: true,
            kind: tr(K::HealthMonitor),
            title: if kind.starts_with("HTTP") && !path.is_empty() {
                format!("{kind} {path}")
            } else {
                kind.to_string()
            },
            lines: vec![line(with(K::ChecksEvery, &or_unknown("delay")))],
            state: State::Set,
        }
    } else {
        off(4, has_pool, K::HealthMonitor)
    };

    Diagram {
        load_balancer,
        listener,
        pool,
        members,
        monitor,
        backend: if has_pool {
            pool_protocol_for(protocol).to_string()
        } else {
            String::new()
        },
    }
}

/// An arrow to the next box; greyed when that box is not created.
fn arrow(label: String, off: bool) -> impl IntoView {
    view! {
        <div class="lbd-arrow" class:off=off aria-hidden="true"><span>{label}</span><i></i></div>
    }
}

fn node(part: Part, step: RwSignal<usize>, go: Callback<usize>) -> impl IntoView {
    let (i, open) = (part.step, part.open);
    // One icon per step's object, in the steps' order.
    let icon = [
        mistica::INTRANET,
        mistica::ETHERNET,
        mistica::MANAGED_LAN,
        mistica::COMPUTER,
        mistica::SHIELD_CHECKED_OK,
    ][i];
    let missing = part.lines.iter().any(|l| l.missing);
    view! {
        <button type="button" class="lbd-node" class:off=part.state == State::Off class:empty=part.state == State::Empty
            class:miss=missing class:mon={i == 4}
            class:here=move || step.get() == i aria-current=move || (step.get() == i).then_some("step")
            aria-disabled=(!open).then_some("true") on:click=move |_| if open { go.run(i) }>
            <span class="lbd-tile"><MisticaIcon paths=icon/></span>
            <span class="lbd-text">
                <small>{part.kind}</small>
                {(!part.title.is_empty()).then(|| view! { <b>{part.title}</b> })}
                {part.lines.into_iter().map(|l| view! { <span class="lbd-line" class:miss=l.missing title=l.text.clone()>{l.text.clone()}</span> }).collect_view()}
            </span>
        </button>
    }
}

/// The diagram of the open wizard: its `values` and loaded `choices`, the current `step`, and
/// `go` to open a box's step. It starts folded behind a button.
#[component]
pub fn LbDiagram(
    values: RwSignal<Vals>,
    choices: RwSignal<Sets>,
    step: RwSignal<usize>,
    go: Callback<usize>,
) -> impl IntoView {
    let i18n = use_i18n();
    let unfolded = RwSignal::new(false);
    // Not the step: a click on a box must not rebuild it (and lose the focus).
    let parts = Memo::new(move |_| values.with(|v| choices.with(|s| diagram(v, s, i18n.lang()))));
    view! {
        <div class="lbd" class:unfolded=move || unfolded.get() role="group"
            aria-label=move || i18n.t(K::LbDiagramLabel)>
            <button type="button" class="lbd-fold" aria-expanded=move || unfolded.get().to_string()
                on:click=move |_| unfolded.update(|u| *u = !*u)>
                {move || i18n.t(K::Diagram)}
            </button>
            {move || {
                let d = parts.get();
                let (no_listener, no_pool) = (d.listener.state == State::Off, d.pool.state == State::Off);
                let no_monitor = d.monitor.state == State::Off;
                view! {
                    <div class="lbd-flow">
                        <div class="lbd-client">
                            <span class="lbd-tile"><MisticaIcon paths=mistica::INTERNET/></span>
                            {i18n.t(K::Clients)}
                        </div>
                        {arrow(String::new(), false)}
                        {node(d.load_balancer, step, go)}
                        {arrow(String::new(), no_listener)}
                        {node(d.listener, step, go)}
                        {arrow(String::new(), no_pool)}
                        {node(d.pool, step, go)}
                        {arrow(d.backend, no_pool)}
                        <div class="lbd-end">
                            {node(d.members, step, go)}
                            <div class="lbd-checks" class:off=no_monitor aria-hidden="true">{i18n.t(K::LbDiagramChecks)}</div>
                            {node(d.monitor, step, go)}
                        </div>
                    </div>
                }
            }}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Choice;

    fn vals(pairs: &[(&str, &str)]) -> Vals {
        let base = [
            ("with_listener", "true"),
            ("with_pool", "true"),
            ("with_monitor", "true"),
            ("listener_protocol", "HTTP"),
            ("listener_port", "80"),
            ("pool_name", "pool-1"),
            ("algorithm", "ROUND_ROBIN"),
            ("monitor_type", "HTTP"),
            ("url_path", "/"),
            ("delay", "5"),
        ];
        base.iter()
            .chain(pairs)
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    fn texts(p: &Part) -> Vec<&str> {
        p.lines.iter().map(|l| l.text.as_str()).collect()
    }

    fn of(pairs: &[(&str, &str)]) -> Diagram {
        diagram(&vals(pairs), &Sets::new(), Lang::EnUs)
    }

    #[test]
    fn a_new_form_asks_for_its_subnet() {
        let d = of(&[]);
        assert_eq!(d.load_balancer.title, "Unnamed");
        assert_eq!(texts(&d.load_balancer), ["Choose a subnet", "IP: next free one"]);
        assert!(d.load_balancer.lines[0].missing);
        assert_eq!(d.listener.title, "HTTP : 80");
        assert_eq!(d.pool.title, "pool-1");
        assert_eq!((d.members.state, d.members.title.as_str()), (State::Empty, "None yet"));
        assert_eq!(d.monitor.title, "HTTP /");
        assert_eq!(texts(&d.monitor), ["checks every 5 s"]);
    }

    #[test]
    fn chosen_options_show_in_their_boxes() {
        let sets: Sets = [(
            ChoiceSet::LbVipSubnets,
            vec![Choice {
                value: "s1".into(),
                label: "private 10.0.0.0/24".into(),
                ..Default::default()
            }],
        )]
        .into();
        let v = vals(&[
            ("vip_subnet", "s1"),
            ("lb_az", "az-b"),
            ("listener_protocol", "TERMINATED_HTTPS"),
            ("connection_limit", "1000"),
            ("lb_advanced", "true"),
            ("timeout_client_data", "60000"),
            ("persistence", "SOURCE_IP"),
            ("tls_enabled", "true"),
        ]);
        let d = diagram(&v, &sets, Lang::EnUs);
        assert_eq!(
            texts(&d.load_balancer),
            ["private 10.0.0.0/24", "IP: next free one", "az-b"]
        );
        assert_eq!(texts(&d.listener), ["max 1000 connections", "advanced options"]);
        assert_eq!(texts(&d.pool), ["ROUND_ROBIN", "sticky: SOURCE_IP", "TLS to members"]);
        assert_eq!(d.backend, "HTTP", "TLS ends at the load balancer");
    }

    #[test]
    fn closed_advanced_options_are_not_mentioned() {
        let d = of(&[("lb_advanced", "false"), ("timeout_client_data", "60000")]);
        assert!(d.listener.lines.is_empty());
    }

    #[test]
    fn members_show_the_first_three() {
        let rows: Vec<MemberRow> = ["10.0.0.1", "fd00::2", "", "10.0.0.4", "10.0.0.5"]
            .iter()
            .map(|a| MemberRow {
                address: a.to_string(),
                port: "80".into(),
                ..Default::default()
            })
            .collect();
        let d = of(&[("members", &serde_json::to_string(&rows).unwrap())]);
        assert_eq!(d.members.kind, "Members (5)");
        assert_eq!(
            texts(&d.members),
            ["10.0.0.1:80", "[fd00::2]:80", "no address:80", "+2 more"]
        );
    }

    #[test]
    fn switched_off_parts_follow_the_steps() {
        let states =
            |d: &Diagram| [&d.listener, &d.pool, &d.members, &d.monitor].map(|p| (p.state == State::Off, p.open));
        let d = of(&[("with_listener", "false")]);
        assert_eq!(states(&d), [(true, true), (true, false), (true, false), (true, false)]);
        assert_eq!(texts(&d.listener), ["Nothing is accepted yet"]);
        assert_eq!(d.backend, "");
        let d = of(&[("with_pool", "false")]);
        assert_eq!(states(&d), [(false, true), (true, true), (true, false), (true, false)]);
        let d = of(&[("with_monitor", "false")]);
        assert_eq!(states(&d), [(false, true), (false, true), (false, true), (true, true)]);
    }
}
