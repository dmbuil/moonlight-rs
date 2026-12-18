//! Detail pages for every clickable resource, following Horizon's layout:
//! breadcrumb, title + actions, tabs, and key/value cards or sub-tables.

use std::sync::Arc;

use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::components::A;
use leptos_router::hooks::use_params_map;

use super::admin::{age_or_dash, enabled, up_pill};
use super::lists::{admin_state, admin_state_pill, attachments, link, moving_status, status_pill};
use crate::api::*;
use crate::components::dialog::{BulkButton, CreateButton, MenuItem, RowActions, SplitActions, caps, data_version};
use crate::components::ops;
use crate::components::table::{DataTable, Select, TimingChip, col};
use crate::components::widgets::{
    Copyable, Skeleton, dash, poll_while_busy, render, short_time, snapshot_busy, volume_busy,
};
use crate::i18n::{K, Lang, bytes, image_visibility, server_group_policy, server_status, t, use_i18n};
use crate::model::*;

// ---------------------------------------------------------------------------
// Shared building blocks
// ---------------------------------------------------------------------------

/// A getter for the route parameter `name` (`:id` in `app.rs`), `""` when it is missing; `Copy`
/// so a page can move it into several closures.
pub(crate) fn param(name: &'static str) -> impl Fn() -> String + Copy + Send + Sync + 'static {
    let params = use_params_map();
    move || params.read().get(name).unwrap_or_default()
}

/// Breadcrumb, title, timing and the action menu of a detail page.
#[component]
pub(crate) fn DetailHeader(
    /// The breadcrumb's group (*Network*, *Compute*…), left out when it is named like the
    /// dashboard (Identity).
    group: K,
    /// The list panel the page belongs to, linked from the breadcrumb.
    panel: K,
    /// That panel's URL.
    href: &'static str,
    /// The resource's name: the page title, the `<title>` and the breadcrumb's last part.
    #[prop(into)]
    name: String,
    /// Milliseconds and API calls of the fetch, for the timing chip.
    timing: (u64, u32),
    /// The page's action menu, the same items as the resource's row menu.
    #[prop(into)]
    items: Signal<Vec<MenuItem>>,
    /// A muted prefix before the title (*Firewall Rule:* name).
    #[prop(optional, into)]
    title_prefix: Option<K>,
) -> impl IntoView {
    let i18n = use_i18n();
    let title = name.clone();
    let location = leptos_router::hooks::use_location();
    let dashboard = move || crate::components::nav::dashboard(&location.pathname.get()).0;
    view! {
        <Title text=title.clone()/>
        <nav class="breadcrumb" aria-label="Breadcrumb">
            <span>{move || i18n.t(dashboard())}</span>
            // Identity's only group is named like the dashboard: *Identity › Users › name*.
            {move || (group != dashboard()).then(|| view! {
                <span class="sep" aria-hidden="true">"/"</span>
                <span>{i18n.t(group)}</span>
            })}
            <span class="sep" aria-hidden="true">"/"</span>
            <A href=href>{move || i18n.t(panel)}</A>
            <span class="sep" aria-hidden="true">"/"</span>
            <span>{name.clone()}</span>
        </nav>
        <div class="page-header">
            <h1>
                {title_prefix.map(|k| view! { <span class="muted">{move || format!("{}: ", i18n.t(k))}</span> })}
                {title}
            </h1>
            <div class="page-actions">
                <TimingChip millis=timing.0 calls=timing.1/>
                {move || view! { <SplitActions items=items.get()/> }}
            </div>
        </div>
    }
}

/// Before a tab's click selects it: stores on the clicked tab where the selected one is, so the
/// stylesheet slides the blue line from there to here (Mística's tabs).
pub(crate) fn slide_tab_line(ev: &leptos::ev::MouseEvent) {
    #[cfg(feature = "hydrate")]
    {
        use wasm_bindgen::JsCast;
        let element = |t: web_sys::EventTarget| t.dyn_into::<web_sys::HtmlElement>().ok();
        let Some(to) = ev.current_target().and_then(element) else {
            return;
        };
        let from = to
            .parent_element()
            .and_then(|bar| bar.query_selector(".active").ok().flatten())
            .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok());
        if let Some(from) = from.filter(|_| to.offset_width() > 0) {
            let style = to.style();
            let _ = style.set_property("--line-dx", &format!("{}px", from.offset_left() - to.offset_left()));
            let _ = style.set_property("--line-dy", &format!("{}px", from.offset_top() - to.offset_top()));
            let scale = f64::from(from.offset_width()) / f64::from(to.offset_width());
            let _ = style.set_property("--line-scale", &scale.to_string());
        }
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = ev;
}

/// A detail page's tab bar: one button per label in `labels`; the page renders the tab whose
/// index `active` holds. `counts[i]`, when above zero, shows a red counter beside the `i`th label
/// (roadmap 174: unhealthy services); missing entries show none.
#[component]
pub(crate) fn Tabs(labels: Vec<K>, active: RwSignal<usize>, #[prop(optional)] counts: Vec<u32>) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <div class="tabs" role="tablist">
            {labels.into_iter().enumerate().map(|(i, k)| {
                let n = counts.get(i).copied().unwrap_or(0);
                view! {
                <button type="button" role="tab"
                    aria-selected=move || (active.get() == i).to_string()
                    class:active=move || active.get() == i
                    on:click=move |ev| { slide_tab_line(&ev); active.set(i); }>
                    {move || i18n.t(k)}
                    {(n > 0).then(|| view! {
                        <span class="tab-count" aria-label=move || format!("{n} {}", i18n.t(K::Unhealthy))>{n}</span>
                    })}
                </button>
            }}).collect_view()}
        </div>
    }
}

/// A titled card holding a `<dl>` of [`Kv`] rows, Horizon's overview blocks.
#[component]
pub(crate) fn Card(title: K, children: Children) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <section class="card">
            <h2>{move || i18n.t(title)}</h2>
            <dl class="kv">{children()}</dl>
        </section>
    }
}

/// One `<dt>`/`<dd>` row of a [`Card`]: the translated `label` and the value in `children`.
#[component]
pub(crate) fn Kv(label: K, children: Children) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <dt>{move || i18n.t(label)}</dt>
        <dd>{children()}</dd>
    }
}

/// *Yes* / *No* in the user's language.
pub(crate) fn yes_no(l: Lang, b: bool) -> &'static str {
    t(l, if b { K::Yes } else { K::No })
}

/// `s` in a monospace span (IDs, CIDRs, addresses).
pub(crate) fn mono(s: impl Into<String>) -> AnyView {
    view! { <span class="mono">{s.into()}</span> }.into_any()
}

/// One monospace line per item, or `-`.
pub(crate) fn lines(items: Vec<String>) -> AnyView {
    if items.is_empty() {
        return "-".into_any();
    }
    view! { <ul class="plain">{items.into_iter().map(|x| view! { <li class="mono">{x}</li> }).collect_view()}</ul> }
        .into_any()
}

/// Key/value pairs as monospace `<dt>`/`<dd>` rows (metadata, properties), or a single `-`.
fn pairs(items: Vec<(String, String)>) -> AnyView {
    if items.is_empty() {
        return view! { <dt>"-"</dt><dd></dd> }.into_any();
    }
    items
        .into_iter()
        .map(|(k, v)| view! { <dt class="mono">{k}</dt><dd>{v}</dd> })
        .collect_view()
        .into_any()
}

/// A port's name, or the start of its ID in parentheses when it has none (Horizon's
/// `(1a2b3c4d)`).
fn port_label(p: &PortRow) -> String {
    if p.name.is_empty() {
        format!("({})", &p.id[..p.id.len().min(8)])
    } else {
        p.name.clone()
    }
}

/// *Attached Device*: a link to the instance when the device is one we could name, the
/// `device_owner` (`network:router_interface`, `network:dhcp`…) for other devices, else *Not
/// attached*.
fn device_cell(p: &PortRow, lang: Lang) -> AnyView {
    match (p.device_id.clone(), p.device_name.clone()) {
        (Some(id), Some(name)) => view! { <A href=format!("/project/instances/{id}")>{name}</A> }.into_any(),
        (Some(_), None) => dash(p.device_owner.clone()).into_any(),
        _ => t(lang, K::NotAttached).into_any(),
    }
}

// ---------------------------------------------------------------------------
// Network → Overview / Subnets / Ports
// ---------------------------------------------------------------------------

/// Network detail: overview, *Subnets* and *Ports* tabs, plus *DHCP Agents* for admins of a
/// cloud that has them.
#[component]
pub fn NetworkDetailPage() -> impl IntoView {
    let i18n = use_i18n();
    let id = param("id");
    let data = Resource::new(move || (id(), data_version()), |(id, _)| get_network(id));
    let tab = RwSignal::new(0usize);
    view! {
        <Transition fallback=|| view! { <Skeleton rows=8/> }>
            {move || render(data.get(), move |td| {
                let d = td.data;
                let row = d.row.clone();
                let items = Signal::derive(move || ops::network_items(i18n.lang(), &row));
                let d = StoredValue::new(d);
                view! {
                    <DetailHeader group=K::NetworkGroup panel=K::Networks href="/project/networks"
                        name=d.with_value(|d| d.row.name.clone()) timing=(td.millis, td.calls) items=items/>
                    <Tabs labels=network_tabs(d.with_value(|d| d.dhcp_agents)) active=tab/>
                    {move || match tab.get() {
                        0 => d.with_value(|d| network_overview(d.clone())).into_any(),
                        1 => d.with_value(|d| network_subnets(d.clone())).into_any(),
                        3 if d.with_value(|d| d.dhcp_agents) => {
                            view! { <NetworkDhcp id=d.with_value(|d| d.row.id.clone())/> }.into_any()
                        }
                        _ => d.with_value(|d| network_ports(d.clone())).into_any(),
                    }}
                }
            })}
        </Transition>
    }
}

/// The network page's tabs.
fn network_tabs(dhcp_agents: bool) -> Vec<K> {
    let mut out = vec![K::Overview, K::Subnets, K::Ports];
    out.extend(dhcp_agents.then_some(K::DhcpAgents));
    out
}

/// *DHCP Agents*' columns for the network `network_id`.
fn dhcp_agent_columns(network_id: String) -> Vec<crate::components::table::Col<NetworkAgent>> {
    vec![
        col(K::Host, |a: &NetworkAgent, _| a.host.clone()).sort_text(|a| a.host.clone()),
        col(K::Status, |a: &NetworkAgent, l| enabled(l, a.admin_up)),
        col(K::ServiceState, |a: &NetworkAgent, l| up_pill(l, a.alive)),
        col(K::LastUpdated, |a: &NetworkAgent, l| age_or_dash(l, &a.heartbeat)),
        col(K::Actions, move |a: &NetworkAgent, l| {
            view! { <RowActions items=ops::dhcp_agent_items(l, &network_id, a)/> }
        })
        .class("actions"),
    ]
}

/// The text the DHCP agents' filter box searches.
fn dhcp_agent_search(a: &NetworkAgent) -> String {
    format!("{} {}", a.host, a.id)
}

/// Network detail › *DHCP Agents*: the agents serving the network, with *Add DHCP Agent* while
/// there is one left to add. Loaded when the tab is opened.
#[component]
fn NetworkDhcp(id: String) -> impl IntoView {
    let i18n = use_i18n();
    let network_id = StoredValue::new(id);
    let data = Resource::new(
        move || (network_id.get_value(), data_version()),
        |(id, _)| get_network_dhcp_agents(id),
    );
    view! {
        <Transition fallback=|| view! { <Skeleton rows=4/> }>
            {move || render(data.get(), move |td| {
                let NetworkDhcpAgents { hosting, others } = td.data;
                let others = StoredValue::new(others);
                view! {
                    {(!others.with_value(Vec::is_empty)).then(|| view! {
                        <div class="subtable-actions">
                            <CreateButton label=Signal::derive(move || i18n.t(K::AddDhcpAgent).to_string())
                                open=Arc::new(move || others.with_value(|o| {
                                    ops::add_dhcp_agent_dialog(i18n.lang(), &network_id.get_value(), o)
                                }))/>
                        </div>
                    })}
                    <DataTable rows=hosting columns=dhcp_agent_columns(network_id.get_value()) search=dhcp_agent_search/>
                }
            })}
        </Transition>
    }
}

/// Network detail › *Overview*: Horizon's *Information* card.
fn network_overview(d: NetworkDetail) -> impl IntoView {
    let i18n = use_i18n();
    let status = d.row.status.clone();
    // Only admins get `provider:*`; members see no provider rows rather than three dashes.
    let provider = d.row.provider.clone().map(|p| {
        view! {
            <Kv label=K::NetworkType>{p.network_type}</Kv>
            <Kv label=K::PhysicalNetwork>{dash(p.physical_network)}</Kv>
            <Kv label=K::SegmentationId>{dash(p.segmentation_id.map(|v| v.to_string()))}</Kv>
        }
    });
    view! {
        <div class="cards">
            <Card title=K::Information>
                <Kv label=K::Name><Copyable value=d.row.name.clone()/></Kv>
                <Kv label=K::Id><Copyable value=d.row.id.clone() mono=true/></Kv>
                <Kv label=K::Description>{dash(d.description.clone())}</Kv>
                <Kv label=K::Project><Copyable value=d.project_id.clone() mono=true/></Kv>
                <Kv label=K::Status>{move || status_pill(&status, i18n.lang())}</Kv>
                <Kv label=K::AdminState>{move || admin_state_pill(i18n.lang(), d.row.admin_up)}</Kv>
                <Kv label=K::Shared>{move || yes_no(i18n.lang(), d.row.shared)}</Kv>
                <Kv label=K::External>{move || yes_no(i18n.lang(), d.row.external)}</Kv>
                {provider}
                <Kv label=K::Mtu>{d.mtu.map(|m| m.to_string()).unwrap_or_else(|| "-".into())}</Kv>
                <Kv label=K::PortSecurity>{move || yes_no(i18n.lang(), d.port_security)}</Kv>
                <Kv label=K::AvailabilityZone>{dash(Some(d.row.availability_zones.join(", ")))}</Kv>
                <Kv label=K::Created>{d.created.as_deref().map(short_time).unwrap_or_else(|| "-".into())}</Kv>
            </Card>
        </div>
    }
}

/// `owned`: the network is the project's; other networks' subnets are read-only. `usage` adds
/// *Used IPs* and *Free IPs* ([`NetworkDetail::ip_usage`]).
fn subnet_columns(
    owned: bool,
    usage: Option<std::collections::HashMap<String, IpUsage>>,
) -> Vec<crate::components::table::Col<SubnetRow>> {
    let mut cols = vec![
        col(K::Name, |s: &SubnetRow, _| {
            link(format!("/project/networks/subnets/{}", s.id), s.name.clone())
        })
        .sort_text(|s| s.name.clone()),
        col(K::NetworkAddress, |s: &SubnetRow, _| mono(s.cidr.clone())).sort_text(|s| s.cidr.clone()),
        col(K::IpVersion, |s: &SubnetRow, _| format!("IPv{}", s.ip_version)),
        col(K::GatewayIp, |s: &SubnetRow, _| mono(dash(s.gateway_ip.clone()))),
        col(K::EnableDhcp, |s: &SubnetRow, l| yes_no(l, s.enable_dhcp)),
    ];
    if let Some(usage) = usage {
        let usage = Arc::new(usage);
        cols.push(ip_count(K::UsedIps, usage.clone(), |u| &u.used));
        cols.push(ip_count(K::FreeIps, usage, |u| &u.free));
    }
    if owned {
        cols.push(
            col(
                K::Actions,
                |s: &SubnetRow, l| view! { <RowActions items=ops::subnet_items(l, s)/> },
            )
            .class("actions"),
        );
    }
    cols
}

/// One count of each subnet's [`IpUsage`], `-` for a subnet Neutron didn't report.
fn ip_count(
    header: K,
    usage: Arc<std::collections::HashMap<String, IpUsage>>,
    count: fn(&IpUsage) -> &String,
) -> crate::components::table::Col<SubnetRow> {
    let sorted = usage.clone();
    col(header, move |s: &SubnetRow, _| {
        dash(usage.get(&s.id).map(|u| count(u).clone()))
    })
    .sort_num(move |s| {
        // Past i64 (an IPv6 subnet) they all sort as "very many".
        sorted.get(&s.id).map_or(-1, |u| count(u).parse().unwrap_or(i64::MAX))
    })
}

/// The text the subnets' filter box searches.
fn subnet_search(s: &SubnetRow) -> String {
    format!("{} {} {}", s.name, s.id, s.cidr)
}

/// A subnet's bulk-delete entry, `(id, name)`; the name falls back to the ID.
fn subnet_bulk_key(s: &SubnetRow) -> Option<(String, String)> {
    let name = if s.name.trim().is_empty() {
        s.id.clone()
    } else {
        s.name.clone()
    };
    Some((s.id.clone(), name))
}

/// Network detail › *Subnets*: the network's subnets, with *Create Subnet* and the bulk
/// *Delete Subnets* when the project owns the network (another's subnets are read-only).
fn network_subnets(d: NetworkDetail) -> impl IntoView {
    let i18n = use_i18n();
    let (id, owned) = (d.row.id.clone(), d.row.owned);
    let usage = d.ip_usage;
    let select = Select {
        key: subnet_bulk_key,
        picked: RwSignal::new(Vec::new()),
    };
    view! {
        {owned.then(|| view! {
            <div class="subtable-actions">
                <BulkButton label=K::DeleteSubnets picked=select.picked
                    open=Arc::new(|l, items| ops::bulk_delete(l, K::DeleteSubnets, items, |id| OsAction::SubnetDelete { id }))/>
                <CreateButton label=Signal::derive(move || i18n.t(K::CreateSubnet).to_string())
                    open=Arc::new(move || ops::create_subnet_dialog(i18n.lang(), &id))/>
            </div>
        })}
        {if owned {
            view! { <DataTable rows=d.subnets columns=subnet_columns(owned, usage) search=subnet_search select=select/> }.into_any()
        } else {
            view! { <DataTable rows=d.subnets columns=subnet_columns(owned, usage) search=subnet_search/> }.into_any()
        }}
    }
}

/// Network detail › *Ports*' columns: name (linked), fixed IPs, MAC, attached device, status,
/// admin state and each port's menu.
fn port_columns() -> Vec<crate::components::table::Col<PortRow>> {
    vec![
        col(K::Name, |p: &PortRow, _| {
            link(format!("/project/networks/ports/{}", p.id), port_label(p))
        })
        .sort_text(port_label),
        col(K::FixedIps, |p: &PortRow, _| lines(p.fixed_ips.clone())),
        col(K::MacAddress, |p: &PortRow, _| mono(p.mac.clone())),
        col(K::AttachedDevice, |p: &PortRow, l| device_cell(p, l)),
        col(K::Status, |p: &PortRow, l| status_pill(&p.status, l)).sort_text(|p| p.status.clone()),
        col(K::AdminState, |p: &PortRow, l| admin_state(l, p.admin_up)),
        col(
            K::Actions,
            |p: &PortRow, l| view! { <RowActions items=ops::port_items(l, p)/> },
        )
        .class("actions"),
    ]
}

/// Search text for a port table: name, ID, fixed IPs, MAC and device name.
fn port_search(p: &PortRow) -> String {
    format!(
        "{} {} {} {} {}",
        p.name,
        p.id,
        p.fixed_ips.join(" "),
        p.mac,
        p.device_name.as_deref().unwrap_or("")
    )
}

/// A port's bulk-delete entry, `(id, label)`; `None` for the ports that have no *Delete Port*
/// either (router interfaces and gateway, DHCP, a load balancer's VIP: [`ops::port_deletable`]).
fn port_bulk_key(p: &PortRow) -> Option<(String, String)> {
    ops::port_deletable(p).then(|| (p.id.clone(), port_label(p)))
}

/// Network detail › *Ports*: the network's ports with *Create Port* and, when the project owns
/// the network, the bulk *Delete Ports*.
fn network_ports(d: NetworkDetail) -> impl IntoView {
    let i18n = use_i18n();
    let (id, owned) = (d.row.id.clone(), d.row.owned);
    let select = Select {
        key: port_bulk_key,
        picked: RwSignal::new(Vec::new()),
    };
    view! {
        <div class="subtable-actions">
            {owned.then(|| view! {
                <BulkButton label=K::DeletePorts picked=select.picked
                    open=Arc::new(|l, items| ops::bulk_delete(l, K::DeletePorts, items, |id| OsAction::PortDelete { id }))/>
            })}
            <CreateButton label=Signal::derive(move || i18n.t(K::CreatePort).to_string())
                open=Arc::new(move || ops::create_port_dialog(i18n.lang(), &id))/>
        </div>
        {if owned {
            view! { <DataTable rows=d.ports columns=port_columns() search=port_search select=select/> }.into_any()
        } else {
            view! { <DataTable rows=d.ports columns=port_columns() search=port_search/> }.into_any()
        }}
    }
}

// ---------------------------------------------------------------------------
// Subnet & port
// ---------------------------------------------------------------------------

/// Subnet detail page.
#[component]
pub fn SubnetDetailPage() -> impl IntoView {
    let i18n = use_i18n();
    let id = param("id");
    let data = Resource::new(move || (id(), data_version()), |(id, _)| get_subnet(id));
    view! {
        <Transition fallback=|| view! { <Skeleton rows=8/> }>
            {move || render(data.get(), move |td| {
                let s = td.data;
                let s2 = s.clone();
                let items = Signal::derive(move || ops::subnet_detail_items(i18n.lang(), &s2));
                let net = s.network_name.clone().unwrap_or_else(|| s.network_id.clone());
                view! {
                    <DetailHeader group=K::NetworkGroup panel=K::Networks href="/project/networks"
                        name=s.name.clone() timing=(td.millis, td.calls) items=items/>
                    <div class="cards">
                        <Card title=K::Information>
                            <Kv label=K::Name><Copyable value=s.name.clone()/></Kv>
                            <Kv label=K::Id><Copyable value=s.id.clone() mono=true/></Kv>
                            <Kv label=K::Network><A href=format!("/project/networks/{}", s.network_id)>{net}</A></Kv>
                            <Kv label=K::Description>{dash(s.description.clone())}</Kv>
                            <Kv label=K::NetworkAddress><Copyable value=s.cidr.clone() mono=true/></Kv>
                            <Kv label=K::IpVersion>{format!("IPv{}", s.ip_version)}</Kv>
                            <Kv label=K::GatewayIp>{mono(dash(s.gateway_ip.clone()))}</Kv>
                            <Kv label=K::EnableDhcp>{move || yes_no(i18n.lang(), s.enable_dhcp)}</Kv>
                            <Kv label=K::AllocationPools>{lines(s.allocation_pools.iter().map(|(a, z)| format!("{a} – {z}")).collect())}</Kv>
                            <Kv label=K::DnsNameServers>{lines(s.dns_nameservers.clone())}</Kv>
                            <Kv label=K::HostRoutes>{lines(s.host_routes.iter().map(|(dest, hop)| format!("{dest} → {hop}")).collect())}</Kv>
                        </Card>
                    </div>
                }
            })}
        </Transition>
    }
}

/// Port detail page.
#[component]
pub fn PortDetailPage() -> impl IntoView {
    let i18n = use_i18n();
    let id = param("id");
    let data = Resource::new(move || (id(), data_version()), |(id, _)| get_port(id));
    view! {
        <Transition fallback=|| view! { <Skeleton rows=8/> }>
            {move || render(data.get(), move |td| {
                let p = td.data;
                let p2 = p.clone();
                let items = Signal::derive(move || ops::port_detail_items(i18n.lang(), &p2));
                let net = p.network_name.clone().unwrap_or_else(|| p.network_id.clone());
                let status = p.status.clone();
                let device = device_cell(&p, i18n.lang());
                let label = port_label(&p);
                view! {
                    <DetailHeader group=K::NetworkGroup panel=K::Networks href="/project/networks"
                        name=label timing=(td.millis, td.calls) items=items/>
                    <div class="cards">
                        <Card title=K::Information>
                            <Kv label=K::Name>{dash(Some(p.name.clone()))}</Kv>
                            <Kv label=K::Id><Copyable value=p.id.clone() mono=true/></Kv>
                            <Kv label=K::Network><A href=format!("/project/networks/{}", p.network_id)>{net}</A></Kv>
                            <Kv label=K::Description>{dash(p.description.clone())}</Kv>
                            <Kv label=K::MacAddress><Copyable value=p.mac.clone() mono=true/></Kv>
                            <Kv label=K::Status>{move || status_pill(&status, i18n.lang())}</Kv>
                            <Kv label=K::AdminState>{move || admin_state(i18n.lang(), p.admin_up)}</Kv>
                            <Kv label=K::VnicType>{dash(p.vnic_type.clone())}</Kv>
                        </Card>
                        <Card title=K::FixedIps>
                            <Kv label=K::IpAddress>{lines(p.fixed_ips.clone())}</Kv>
                        </Card>
                        <Card title=K::AttachedDevice>
                            <Kv label=K::DeviceOwner>{mono(dash(p.device_owner.clone()))}</Kv>
                            <Kv label=K::AttachedDevice>{device}</Kv>
                            <Kv label=K::SecurityGroups>{lines(p.security_groups.clone())}</Kv>
                        </Card>
                    </div>
                }
            })}
        </Transition>
    }
}

// ---------------------------------------------------------------------------
// Router → Overview / Interfaces / Static Routes
// ---------------------------------------------------------------------------

/// Router detail: overview, *Interfaces* and *Static Routes* tabs.
#[component]
pub fn RouterDetailPage() -> impl IntoView {
    let i18n = use_i18n();
    let id = param("id");
    let data = Resource::new(move || (id(), data_version()), |(id, _)| get_router(id));
    let tab = RwSignal::new(0usize);
    view! {
        <Transition fallback=|| view! { <Skeleton rows=8/> }>
            {move || render(data.get(), move |td| {
                let d = td.data;
                let row = d.row.clone();
                let items = Signal::derive(move || ops::router_items(i18n.lang(), &row));
                let d = StoredValue::new(d);
                view! {
                    <DetailHeader group=K::NetworkGroup panel=K::Routers href="/project/routers"
                        name=d.with_value(|d| d.row.name.clone()) timing=(td.millis, td.calls) items=items/>
                    <Tabs labels=vec![K::Overview, K::Interfaces, K::StaticRoutes] active=tab/>
                    {move || match tab.get() {
                        0 => d.with_value(|d| router_overview(d.clone())).into_any(),
                        1 => d.with_value(|d| router_interfaces(d.clone())).into_any(),
                        _ => d.with_value(|d| router_routes(d.clone())).into_any(),
                    }}
                }
            })}
        </Transition>
    }
}

/// Router detail › *Overview*: *Information* and *External Network* (gateway network, its
/// fixed IPs with their subnet, SNAT).
fn router_overview(d: RouterDetail) -> impl IntoView {
    let i18n = use_i18n();
    let status = d.row.status.clone();
    let ext = match (d.row.external_network_id.clone(), d.row.external_network.clone()) {
        (Some(id), name) => {
            let label = name.unwrap_or_else(|| id.clone());
            view! { <A href=format!("/project/networks/{id}")>{label}</A> }.into_any()
        }
        _ => "-".into_any(),
    };
    // The policy by name (not a link, user's choice), with the ID as a tooltip.
    let qos = match d.gateway_qos.clone() {
        Some(q) => view! { <span title=q.id>{q.name}</span> }.into_any(),
        None => "-".into_any(),
    };
    view! {
        <div class="cards">
            <Card title=K::Information>
                <Kv label=K::Name><Copyable value=d.row.name.clone()/></Kv>
                <Kv label=K::Id><Copyable value=d.row.id.clone() mono=true/></Kv>
                <Kv label=K::Description>{dash(d.description.clone())}</Kv>
                <Kv label=K::Project><Copyable value=d.project_id.clone() mono=true/></Kv>
                <Kv label=K::Status>{move || status_pill(&status, i18n.lang())}</Kv>
                <Kv label=K::AdminState>{move || admin_state_pill(i18n.lang(), d.row.admin_up)}</Kv>
                <Kv label=K::AvailabilityZone>{dash(Some(d.row.availability_zones.join(", ")))}</Kv>
            </Card>
            <Card title=K::ExternalNetwork>
                <Kv label=K::ExternalNetwork>{ext}</Kv>
                <Kv label=K::ExternalFixedIps>{lines(d.gateway_ips.iter().map(|(ip, sn)| if sn.is_empty() { ip.clone() } else { format!("{ip} · {} {sn}", t(i18n.lang(), K::Subnet)) }).collect())}</Kv>
                <Kv label=K::Snat>{move || d.row.snat.map(|s| yes_no(i18n.lang(), s)).unwrap_or("-")}</Kv>
                {needs::QOS_GATEWAY.met(&caps()).then(|| view! {
                    <Kv label=K::QosPolicy>{qos}</Kv>
                })}
            </Card>
        </div>
    }
}

/// An interface's bulk-delete entry, `(port id, fixed IPs)`; `None` for the gateway port, which
/// is cleared with *Clear Gateway*, not deleted as an interface.
fn interface_bulk_key(p: &PortRow) -> Option<(String, String)> {
    if p.device_owner.as_deref() == Some("network:router_gateway") {
        return None;
    }
    let label = p.fixed_ips.join(", ");
    Some((p.id.clone(), if label.is_empty() { p.id.clone() } else { label }))
}

/// Router detail › *Interfaces*: the router's ports with *Add Interface*, the bulk *Delete
/// Interfaces* and each interface's menu.
fn router_interfaces(d: RouterDetail) -> impl IntoView {
    let i18n = use_i18n();
    let rid = d.row.id.clone();
    let rid2 = rid.clone();
    let rid3 = rid.clone();
    let select = Select {
        key: interface_bulk_key,
        picked: RwSignal::new(Vec::new()),
    };
    let columns = vec![
        col(K::Name, |p: &PortRow, _| {
            link(format!("/project/networks/ports/{}", p.id), port_label(p))
        }),
        col(K::FixedIps, |p: &PortRow, _| lines(p.fixed_ips.clone())),
        col(K::Network, |p: &PortRow, _| {
            let n = p.network_name.clone().unwrap_or_else(|| p.network_id.clone());
            view! { <A href=format!("/project/networks/{}", p.network_id)>{n}</A> }
        }),
        col(K::Status, |p: &PortRow, l| status_pill(&p.status, l)),
        col(K::Type, |p: &PortRow, _| mono(dash(p.device_owner.clone()))),
        col(K::AdminState, |p: &PortRow, l| admin_state(l, p.admin_up)),
        col(
            K::Actions,
            move |p: &PortRow, l| view! { <RowActions items=ops::interface_items(l, &rid2, p)/> },
        )
        .class("actions"),
    ];
    view! {
        <div class="subtable-actions">
            <BulkButton label=K::DeleteInterfaces picked=select.picked
                open=Arc::new(move |l, items| ops::bulk_delete(l, K::DeleteInterfaces, items, |port_id| OsAction::RouterRemoveInterface { id: rid3.clone(), port_id }))/>
            <CreateButton label=Signal::derive(move || i18n.t(K::AddInterface).to_string())
                open=Arc::new(move || ops::add_interface_dialog(i18n.lang(), &rid))/>
        </div>
        <DataTable rows=d.interfaces columns=columns search=port_search select=select/>
    }
}

/// Router detail › *Static Routes*. With `extraroute-atomic` each route is added or removed
/// alone; with only `extraroute` the whole list is replaced, so the dialogs get the current
/// routes; with neither the table is read-only.
fn router_routes(d: RouterDetail) -> impl IntoView {
    let i18n = use_i18n();
    let rid = d.row.id.clone();
    let rid2 = rid.clone();
    // Atomic add/remove needs `extraroute-atomic`; with plain `extraroute` the
    // whole list is replaced; with neither, routes are read-only.
    let c = caps();
    let atomic = needs::STATIC_ROUTES.met(&c);
    let editable = atomic || needs::STATIC_ROUTES_LIST.met(&c);
    let current = (!atomic).then(|| d.routes.clone());
    let current2 = current.clone();
    let mut columns = vec![
        col(K::Destination, |r: &(String, String), _| mono(r.0.clone())),
        col(K::NextHop, |r: &(String, String), _| mono(r.1.clone())),
    ];
    if editable {
        columns.push(
            col(K::Actions, move |r: &(String, String), l| view! { <RowActions items=ops::route_items(l, &rid2, r, current2.as_deref())/> })
                .class("actions"),
        );
    }
    view! {
        {editable.then(|| view! {
            <div class="subtable-actions">
                <CreateButton label=Signal::derive(move || i18n.t(K::AddStaticRoute).to_string())
                    open=Arc::new(move || ops::add_route_dialog(i18n.lang(), &rid, current.clone()))/>
            </div>
        })}
        <DataTable rows=d.routes columns=columns search=|r: &(String, String)| format!("{} {}", r.0, r.1)/>
    }
}

// ---------------------------------------------------------------------------
// Security group → rules
// ---------------------------------------------------------------------------

/// Security group detail: its rules.
#[component]
pub fn SecurityGroupDetailPage() -> impl IntoView {
    let i18n = use_i18n();
    let id = param("id");
    let data = Resource::new(move || (id(), data_version()), |(id, _)| get_security_group(id));
    view! {
        <Transition fallback=|| view! { <Skeleton rows=8/> }>
            {move || render(data.get(), move |td| {
                let g = td.data;
                let (gid, gname, gdesc) = (g.id.clone(), g.name.clone(), g.description.clone());
                let items = Signal::derive(move || ops::security_group_items(i18n.lang(), &gid, &gname, gdesc.as_deref(), false));
                let gid = g.id.clone();
                let columns = vec![
                    col(K::Direction, |r: &RuleRow, l| t(l, if r.direction == "egress" { K::Egress } else { K::Ingress }))
                        .sort_text(|r| r.direction.clone()),
                    col(K::EtherType, |r: &RuleRow, _| r.ethertype.clone()).sort_text(|r| r.ethertype.clone()),
                    col(K::IpProtocol, |r: &RuleRow, _| r.protocol.clone()).sort_text(|r| r.protocol.clone()),
                    col(K::PortRange, |r: &RuleRow, _| mono(r.port_range.clone())),
                    col(K::Remote, |r: &RuleRow, _| mono(r.remote.clone())),
                    col(K::Description, |r: &RuleRow, _| dash(r.description.clone())),
                    col(K::Actions, |r: &RuleRow, l| view! { <RowActions items=ops::rule_items(l, r)/> }).class("actions"),
                ];
                view! {
                    <DetailHeader group=K::NetworkGroup panel=K::SecurityGroups href="/project/security_groups"
                        name=g.name.clone() timing=(td.millis, td.calls) items=items title_prefix=K::ManageRules/>
                    <div class="subtable-actions">
                        <CreateButton label=Signal::derive(move || i18n.t(K::AddRule).to_string())
                            open=Arc::new(move || ops::add_rule_dialog(i18n.lang(), &gid))/>
                    </div>
                    <DataTable rows=g.rules columns=columns
                        search=|r: &RuleRow| format!("{} {} {} {} {}", r.direction, r.ethertype, r.protocol, r.port_range, r.remote)/>
                }
            })}
        </Transition>
    }
}

// ---------------------------------------------------------------------------
// Volume, snapshot, image, key pair
// ---------------------------------------------------------------------------

/// Cinder's messages about a volume or snapshot; absent below volume API 3.3.
#[component]
fn MessagesSection(messages: Vec<VolumeMessage>) -> impl IntoView {
    let i18n = use_i18n();
    // Built outside `view!`, where type-checking a `vec![col(…)]` can hang rustc.
    let columns = StoredValue::new(vec![
        col(K::Created, |m: &VolumeMessage, _| short_time(&m.created))
            .sort_text(|m| m.created.clone())
            .class("nowrap"),
        col(K::MessageLevel, |m: &VolumeMessage, _| m.level.clone()),
        col(K::Message, |m: &VolumeMessage, _| m.message.clone()),
        col(
            K::RequestId,
            |m: &VolumeMessage, _| view! { <span class="mono">{dash(m.request_id.clone())}</span> },
        ),
    ]);
    let rows = StoredValue::new(messages);
    move || {
        needs::VOLUME_MESSAGES.met(&caps()).then(|| {
            view! {
                <h2 class="section-title">{move || i18n.t(K::VolumeMessages)}</h2>
                <DataTable rows=rows.get_value() columns=columns.get_value()
                    search=|m: &VolumeMessage| format!("{} {}", m.message, m.level)/>
            }
        })
    }
}

/// Volume detail: overview, snapshots and Cinder's messages; refreshes while the
/// volume changes state.
#[component]
pub fn VolumeDetailPage() -> impl IntoView {
    let i18n = use_i18n();
    let id = param("id");
    let data = Resource::new(move || (id(), data_version()), |(id, _)| get_volume(id));
    // Follows a volume that is changing state. A volume deleted
    // meanwhile turns the next fetch into a 404: polling stops and the
    // friendly not-found page shows.
    let polling = poll_while_busy(data, move || {
        data.with(|r| matches!(r, Some(Ok(td)) if volume_busy(&td.data.volume.status)))
    });
    view! {
        <Transition fallback=|| view! { <Skeleton rows=8/> }>
            {move || render(data.get(), move |td| {
                let d = td.data;
                let v = d.volume.clone();
                let v2 = v.clone();
                let items = Signal::derive(move || ops::volume_items(i18n.lang(), &v2));
                let status = v.status.clone();
                let attached = attachments(&v);
                let snap_cols = vec![
                    col(K::Name, |s: &Snapshot, _| link(format!("/project/snapshots/{}", s.id), s.name.clone())),
                    col(K::Size, |s: &Snapshot, _| format!("{} GiB", s.size_gb)).class("num"),
                    col(K::Status, |s: &Snapshot, l| status_pill(&s.status, l)),
                    col(K::Created, |s: &Snapshot, _| short_time(&s.created)).class("nowrap"),
                ];
                view! {
                    <DetailHeader group=K::VolumesGroup panel=K::Volumes href="/project/volumes"
                        name=v.name.clone() timing=(td.millis, td.calls) items=items/>
                    <div class="cards">
                        <Card title=K::Information>
                            <Kv label=K::Name><Copyable value=v.name.clone()/></Kv>
                            <Kv label=K::Id><Copyable value=v.id.clone() mono=true/></Kv>
                            <Kv label=K::Description>{dash(v.description.clone())}</Kv>
                            <Kv label=K::Status>{move || moving_status(&status, i18n.lang(), volume_busy(&status))} {move || polling.get().then(|| view! { <span class="updating">{i18n.t(K::Updating)}</span> })}</Kv>
                            <Kv label=K::AvailabilityZone>{dash(v.availability_zone.clone())}</Kv>
                            <Kv label=K::Created>{short_time(&d.created)}</Kv>
                            {v.transfer.clone().map(|tf| view! {
                                <Kv label=K::TransferName>{tf.name}</Kv>
                                <Kv label=K::TransferId><Copyable value=tf.id mono=true/></Kv>
                            })}
                        </Card>
                        <Card title=K::Specs>
                            <Kv label=K::Size>{format!("{} GiB", v.size_gb)}</Kv>
                            <Kv label=K::VolumeType>{dash(v.volume_type.clone())}</Kv>
                            <Kv label=K::Bootable>{move || yes_no(i18n.lang(), v.bootable)}</Kv>
                            <Kv label=K::Encrypted>{move || yes_no(i18n.lang(), v.encrypted)}</Kv>
                            <Kv label=K::Multiattach>{move || yes_no(i18n.lang(), d.multiattach)}</Kv>
                            <Kv label=K::ImageName>{dash(d.source_image.clone())}</Kv>
                            <Kv label=K::SourceSnapshot>{match d.source_snapshot_id.clone() {
                                Some(s) => view! { <A href=format!("/project/snapshots/{s}")>{s.clone()}</A> }.into_any(),
                                None => "-".into_any(),
                            }}</Kv>
                        </Card>
                        <Card title=K::AttachedTo>
                            <Kv label=K::Instance>{attached}</Kv>
                        </Card>
                        <Card title=K::Metadata>{pairs(d.metadata.clone())}</Card>
                        <Card title=K::ImageMetadata>{pairs(d.image_metadata.clone())}</Card>
                    </div>
                    <h2 class="section-title">{move || i18n.t(K::Snapshots)}</h2>
                    <DataTable rows=d.snapshots.clone() columns=snap_cols search=|s: &Snapshot| s.name.clone()/>
                    <MessagesSection messages=d.messages.clone()/>
                }
            })}
        </Transition>
    }
}

/// Volume snapshot detail: overview, metadata and Cinder's messages; refreshes while
/// the snapshot changes state.
#[component]
pub fn SnapshotDetailPage() -> impl IntoView {
    let i18n = use_i18n();
    let id = param("id");
    let data = Resource::new(move || (id(), data_version()), |(id, _)| get_snapshot(id));
    // As for volumes.
    let polling = poll_while_busy(data, move || {
        data.with(|r| matches!(r, Some(Ok(td)) if snapshot_busy(&td.data.snapshot.status)))
    });
    view! {
        <Transition fallback=|| view! { <Skeleton rows=6/> }>
            {move || render(data.get(), move |td| {
                let d = td.data;
                let s = d.snapshot;
                let s2 = s.clone();
                let items = Signal::derive(move || ops::snapshot_items(i18n.lang(), &s2));
                let status = s.status.clone();
                let vol = s.volume_name.clone().unwrap_or_else(|| s.volume_id.clone());
                view! {
                    <DetailHeader group=K::VolumesGroup panel=K::Snapshots href="/project/snapshots"
                        name=s.name.clone() timing=(td.millis, td.calls) items=items/>
                    <div class="cards">
                        <Card title=K::Information>
                            <Kv label=K::Name><Copyable value=s.name.clone()/></Kv>
                            <Kv label=K::Id><Copyable value=s.id.clone() mono=true/></Kv>
                            <Kv label=K::Description>{dash(s.description.clone())}</Kv>
                            <Kv label=K::Status>{move || moving_status(&status, i18n.lang(), snapshot_busy(&status))} {move || polling.get().then(|| view! { <span class="updating">{i18n.t(K::Updating)}</span> })}</Kv>
                            <Kv label=K::Size>{format!("{} GiB", s.size_gb)}</Kv>
                            <Kv label=K::Volume><A href=format!("/project/volumes/{}", s.volume_id)>{vol}</A></Kv>
                            <Kv label=K::Created>{short_time(&s.created)}</Kv>
                        </Card>
                        <Card title=K::Metadata>{pairs(s.metadata.clone())}</Card>
                    </div>
                    <MessagesSection messages=d.messages.clone()/>
                }
            })}
        </Transition>
    }
}

/// Volume backup detail (`backup` plugin); refreshes while it is `creating`,
/// `restoring` or `deleting`, which `snapshot_busy` covers.
#[component]
pub fn BackupDetailPage() -> impl IntoView {
    let i18n = use_i18n();
    let id = param("id");
    let data = Resource::new(move || (id(), data_version()), |(id, _)| get_backup(id));
    let polling = poll_while_busy(data, move || {
        data.with(|r| matches!(r, Some(Ok(td)) if snapshot_busy(&td.data.status)))
    });
    view! {
        <Transition fallback=|| view! { <Skeleton rows=6/> }>
            {move || render(data.get(), move |td| {
                let b = td.data;
                let b2 = b.clone();
                let items = Signal::derive(move || ops::backup_items(i18n.lang(), &b2));
                let status = b.status.clone();
                view! {
                    <DetailHeader group=K::VolumesGroup panel=K::Backups href="/project/backups"
                        name=b.name.clone() timing=(td.millis, td.calls) items=items/>
                    <div class="cards">
                        <Card title=K::Information>
                            <Kv label=K::Name><Copyable value=b.name.clone()/></Kv>
                            <Kv label=K::Id><Copyable value=b.id.clone() mono=true/></Kv>
                            <Kv label=K::Description>{dash(b.description.clone())}</Kv>
                            <Kv label=K::Status>{move || moving_status(&status, i18n.lang(), snapshot_busy(&status))} {move || polling.get().then(|| view! { <span class="updating">{i18n.t(K::Updating)}</span> })}</Kv>
                            <Kv label=K::FailReason>{dash(b.fail_reason.clone())}</Kv>
                            <Kv label=K::Size>{format!("{} GiB", b.size_gb)}</Kv>
                            <Kv label=K::Volume><A href=format!("/project/volumes/{}", b.volume.id)>{b.volume.name.clone()}</A></Kv>
                            <Kv label=K::SourceSnapshot>{dash(b.snapshot_id.clone())}</Kv>
                            <Kv label=K::IncrementalBackup>{t(i18n.lang(), if b.incremental { K::Yes } else { K::No })}</Kv>
                            <Kv label=K::BackupContainer>{dash(b.container.clone())}</Kv>
                            <Kv label=K::AvailabilityZone>{dash(b.availability_zone.clone())}</Kv>
                            <Kv label=K::Created>{short_time(&b.created)}</Kv>
                        </Card>
                    </div>
                }
            })}
        </Transition>
    }
}

/// Image detail: overview and custom properties.
#[component]
pub fn ImageDetailPage() -> impl IntoView {
    let i18n = use_i18n();
    let id = param("id");
    let data = Resource::new(move || (id(), data_version()), |(id, _)| get_image(id));
    view! {
        <Transition fallback=|| view! { <Skeleton rows=8/> }>
            {move || render(data.get(), move |td| {
                let d = td.data;
                let im = d.image.clone();
                let im2 = im.clone();
                let items = Signal::derive(move || ops::image_items(i18n.lang(), &im2));
                let status = im.status.clone();
                let owner = super::lists::owner_cell(&im);
                let (description, vis) = (dash(im.property("description").map(str::to_string)), im.visibility.clone());
                view! {
                    <DetailHeader group=K::Compute panel=K::Images href="/project/images"
                        name=im.name.clone() timing=(td.millis, td.calls) items=items/>
                    <div class="cards">
                        <Card title=K::Information>
                            <Kv label=K::Name><Copyable value=im.name.clone()/></Kv>
                            <Kv label=K::Id><Copyable value=im.id.clone() mono=true/></Kv>
                            <Kv label=K::Owner>
                                {owner}
                                {d.owner.clone().map(|o| view! { <div class="mono muted">{o}</div> })}
                            </Kv>
                            <Kv label=K::Status>{move || status_pill(&status, i18n.lang())}</Kv>
                            <Kv label=K::Type>{move || t(i18n.lang(), if im.is_snapshot { K::ImageTypeSnapshot } else { K::ImageTypeImage })}</Kv>
                            <Kv label=K::Description>{description}</Kv>
                            <Kv label=K::Visibility>{move || image_visibility(i18n.lang(), &vis)}</Kv>
                            <Kv label=K::Protected>{move || yes_no(i18n.lang(), im.protected)}</Kv>
                            <Kv label=K::Created>{d.created.as_deref().map(short_time).unwrap_or_else(|| "-".into())}</Kv>
                            <Kv label=K::Updated>{d.updated.as_deref().map(short_time).unwrap_or_else(|| "-".into())}</Kv>
                        </Card>
                        <Card title=K::Specs>
                            <Kv label=K::Size>{im.size.map(bytes).unwrap_or_else(|| "-".into())}</Kv>
                            <Kv label=K::VirtualSize>{d.virtual_size.map(bytes).unwrap_or_else(|| "-".into())}</Kv>
                            <Kv label=K::DiskFormat>{dash(im.disk_format.clone()).to_uppercase()}</Kv>
                            <Kv label=K::ContainerFormat>{dash(d.container_format.clone()).to_uppercase()}</Kv>
                            <Kv label=K::MinDisk>{d.image.min_disk_gb.map(|g| format!("{g} GB")).unwrap_or_else(|| "-".into())}</Kv>
                            <Kv label=K::MinRam>{d.image.min_ram_mb.map(|m| format!("{m} MB")).unwrap_or_else(|| "-".into())}</Kv>
                            <Kv label=K::Checksum>{mono(dash(d.checksum.clone()))}</Kv>
                            <Kv label=K::Tags>{dash(Some(d.tags.join(", ")))}</Kv>
                        </Card>
                        <Card title=K::CustomProperties>{pairs(d.properties.iter().filter(|(k, _)| k != "description").cloned().collect())}</Card>
                    </div>
                }
            })}
        </Transition>
    }
}

/// Server group detail: policy, rules and the member instances.
#[component]
pub fn ServerGroupDetailPage() -> impl IntoView {
    let i18n = use_i18n();
    let id = param("id");
    let data = Resource::new(move || (id(), data_version()), |(i, _)| get_server_group(i));
    view! {
        <Transition fallback=|| view! { <Skeleton rows=6/> }>
            {move || render(data.get(), move |td| {
                let d = td.data;
                let g = d.group.clone();
                let items = Signal::derive(move || ops::server_group_items(i18n.lang(), &g));
                let policy = d.group.policies.clone();
                let rules: Vec<String> = d.rules.iter().map(|(k, v)| format!("{k} = {v}")).collect();
                let columns = vec![
                    col(K::Name, |m: &GroupMember, _| link(format!("/project/instances/{}", m.id), m.name.clone().unwrap_or_else(|| m.id.clone())))
                        .sort_text(|m| m.name.clone().unwrap_or_default()),
                    col(K::Status, |m: &GroupMember, l| match &m.status {
                        Some(s) => server_status(l, s).into_any(),
                        None => "-".into_any(),
                    }),
                    col(K::Id, |m: &GroupMember, _| mono(m.id.clone())),
                ];
                view! {
                    <DetailHeader group=K::Compute panel=K::ServerGroups href="/project/server_groups"
                        name=d.group.name.clone() timing=(td.millis, td.calls) items=items/>
                    <div class="cards">
                        <Card title=K::Information>
                            <Kv label=K::Name><Copyable value=d.group.name.clone()/></Kv>
                            <Kv label=K::Id><Copyable value=d.group.id.clone() mono=true/></Kv>
                            <Kv label=K::Policy>{move || dash(Some(policy.iter().map(|p| server_group_policy(i18n.lang(), p)).collect::<Vec<_>>().join(", ")))}</Kv>
                            <Kv label=K::Rules>{lines(rules)}</Kv>
                            <Kv label=K::ProjectId>{mono(dash(d.project_id.clone()))}</Kv>
                            <Kv label=K::UserId>{mono(dash(d.user_id.clone()))}</Kv>
                        </Card>
                    </div>
                    <h2 class="section-title">{move || i18n.t(K::Members)}</h2>
                    <DataTable rows=d.members columns=columns search=|m: &GroupMember| format!("{} {}", m.name.clone().unwrap_or_default(), m.id)/>
                }
            })}
        </Transition>
    }
}

/// Key pair detail: type, fingerprint and public key.
#[component]
pub fn KeyPairDetailPage() -> impl IntoView {
    let i18n = use_i18n();
    let name = param("name");
    let data = Resource::new(move || (name(), data_version()), |(n, _)| get_keypair(n));
    view! {
        <Transition fallback=|| view! { <Skeleton rows=4/> }>
            {move || render(data.get(), move |td| {
                let k = td.data;
                let n = k.name.clone();
                let items = Signal::derive(move || ops::keypair_items(i18n.lang(), &n));
                view! {
                    <DetailHeader group=K::Compute panel=K::KeyPairs href="/project/key_pairs"
                        name=k.name.clone() timing=(td.millis, td.calls) items=items/>
                    <div class="cards">
                        <Card title=K::Information>
                            <Kv label=K::Name><Copyable value=k.name.clone()/></Kv>
                            <Kv label=K::Type>{dash(k.key_type.clone())}</Kv>
                            <Kv label=K::Fingerprint><Copyable value=k.fingerprint.clone() mono=true/></Kv>
                            <Kv label=K::Created>{k.created.as_deref().map(short_time).unwrap_or_else(|| "-".into())}</Kv>
                        </Card>
                    </div>
                    <h2 class="section-title">{move || i18n.t(K::PublicKey)}</h2>
                    <div class="pubkey"><Copyable value=k.public_key.clone() mono=true/></div>
                }
            })}
        </Transition>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn port(owner: Option<&str>, ips: &[&str]) -> PortRow {
        PortRow {
            id: "p1".into(),
            name: String::new(),
            network_id: "n1".into(),
            network_name: None,
            fixed_ips: ips.iter().map(|s| s.to_string()).collect(),
            subnet_ids: vec![],
            mac: String::new(),
            status: "ACTIVE".into(),
            admin_up: true,
            device_owner: owner.map(Into::into),
            device_id: None,
            device_name: None,
            security_groups: vec![],
            vnic_type: None,
            description: None,
            port_security: true,
            security_group_ids: vec![],
        }
    }

    #[test]
    fn the_gateway_port_is_not_selectable_for_bulk_interface_delete() {
        assert_eq!(
            interface_bulk_key(&port(Some("network:router_interface"), &["10.0.0.1", "10.0.1.1"])),
            Some(("p1".into(), "10.0.0.1, 10.0.1.1".into()))
        );
        assert_eq!(
            interface_bulk_key(&port(Some("network:router_gateway"), &["203.0.113.4"])),
            None
        );
        assert_eq!(
            interface_bulk_key(&port(None, &[])),
            Some(("p1".into(), "p1".into())),
            "no fixed IP: the port ID labels the entry"
        );
    }

    #[test]
    fn only_ports_with_a_delete_are_selectable_for_bulk_port_delete() {
        let mut p = port(Some("compute:nova"), &["10.0.0.5"]);
        p.name = "web".into();
        assert_eq!(port_bulk_key(&p), Some(("p1".into(), "web".into())));
        assert_eq!(
            port_bulk_key(&port(None, &[])),
            Some(("p1".into(), "(p1)".into())),
            "unnamed: Horizon's short ID"
        );
        for owner in [
            "network:router_interface",
            "network:router_gateway",
            "network:dhcp",
            "Octavia",
        ] {
            assert_eq!(
                port_bulk_key(&port(Some(owner), &[])),
                None,
                "{owner} is managed by its owner"
            );
        }
    }

    #[test]
    fn subnets_are_selected_by_id_and_labelled_by_name() {
        let subnet = |name: &str| SubnetRow {
            id: "s1".into(),
            name: name.into(),
            network_id: "n1".into(),
            network_name: None,
            cidr: "10.0.0.0/24".into(),
            ip_version: 4,
            gateway_ip: None,
            enable_dhcp: true,
            allocation_pools: vec![],
            dns_nameservers: vec![],
            host_routes: vec![],
            description: None,
        };
        assert_eq!(subnet_bulk_key(&subnet("web")), Some(("s1".into(), "web".into())));
        assert_eq!(subnet_bulk_key(&subnet(" ")), Some(("s1".into(), "s1".into())));
    }
}
