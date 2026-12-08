//! Which way a firewall policy filters: *Create Firewall Group*'s diagram over its two
//! policies (with the Heat resource icons of the stack *Topology* graph) and the arrow
//! beside each policy's box, in the same two colours.

use leptos::prelude::*;

use super::heat_icons::{BOX, Icon};
use crate::i18n::{K, use_i18n};

/// A direction of traffic, seen from the router or instance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flow {
    /// Ingress: into the device.
    In,
    /// Egress: out of it.
    Out,
}

impl Flow {
    fn class(self) -> &'static str {
        match self {
            Flow::In => "flow-in",
            Flow::Out => "flow-out",
        }
    }
}

/// An arrow into a bracket (ingress) or out of it (egress).
#[component]
pub fn FlowArrow(flow: Flow) -> impl IntoView {
    let arrow = match flow {
        Flow::In => "M3 12h11m0 0-4-4m4 4-4 4",
        Flow::Out => "M14 12H3m0 0 4-4m-4 4 4 4",
    };
    view! {
        <svg class=format!("flow-arrow {}", flow.class()) width="28" height="28" viewBox="0 0 24 24" fill="none"
            stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M14 4h5a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1h-5"></path>
            <path d=arrow></path>
        </svg>
    }
}

fn heat(icon: Icon) -> impl IntoView {
    view! {
        <svg class="flow-icon" width="40" height="40" viewBox=format!("0 0 {BOX} {BOX}") fill="currentColor" aria-hidden="true">
            <path d=icon.path()></path>
        </svg>
    }
}

/// The network behind a port on one side, the router or instance on the other, ingress
/// running towards the device and egress back.
#[component]
pub fn FirewallFlow() -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <div class="flow-figure" role="img" aria-label=move || i18n.t(K::FirewallFlowLabel)>
            <div class="flow-node">
                <span>{heat(Icon::NeutronNet)}</span>
                {move || i18n.t(K::NetworkBehindPort)}
            </div>
            <div class="flow-ways">
                <div class="flow-way flow-in">{move || i18n.t(K::Ingress)}<i></i></div>
                <div class="flow-way flow-out"><i></i>{move || i18n.t(K::Egress)}</div>
            </div>
            <div class="flow-node flow-device">
                <span>{heat(Icon::NeutronRouter)}{heat(Icon::NovaServer)}</span>
                {move || i18n.t(K::RouterOrInstance)}
            </div>
        </div>
    }
}
