//! The page of a sidebar section (Project › Compute, Admin › Network…): what the section is for and
//! a card per panel with what to expect from it and how many rows the project (or, in Admin, the
//! cloud) has in it. Reached by clicking the section in the sidebar.

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_location;

use crate::api::panel_count;
use crate::components::dialog::Dialogs;
use crate::components::mistica_icons::{self as ic, MisticaIcon};
use crate::components::nav;
use crate::components::widgets::PageHeader;
use crate::i18n::{K, items_count, use_i18n};

/// The icon of a section, as the sidebar shows it.
pub fn group_icon(label: K) -> &'static [&'static str] {
    match label {
        K::Compute => ic::MICROCHIP,
        K::VolumesGroup | K::VolumeAdminGroup => ic::DATABASE,
        K::NetworkGroup => ic::DATA_NETWORK,
        K::KeyManager => ic::LOCK_CLOSED,
        K::Orchestration => ic::LAYERS,
        K::Monitoring => ic::BAR_CHART,
        K::Identity => ic::PEOPLE_NETWORK,
        _ => ic::CONTROLS,
    }
}

/// The icon of a panel's card.
fn panel_icon(href: &str) -> &'static [&'static str] {
    match href {
        "/project/instances" | "/admin/instances" => ic::COMPUTER,
        "/project/images" | "/admin/images" => ic::COPY,
        "/project/key_pairs" => ic::KEY,
        "/project/server_groups" => ic::CONNECTION_DOT_SQUARE_REGULAR,
        "/project/volumes" | "/admin/volumes" => ic::HARD_DISK,
        "/project/snapshots" | "/admin/snapshots" => ic::PHOTO_CAMERA,
        "/project/backups" => ic::ARCHIVE,
        "/project/volume_groups" | "/admin/volume_groups" => ic::BOX,
        "/project/vg_snapshots" | "/admin/vg_snapshots" => ic::GALLERY,
        "/project/network_topology" => ic::CONNECTIONS,
        "/project/networks" | "/admin/networks" => ic::ETHERNET,
        "/project/routers" | "/admin/routers" => ic::CLOUD_DISTRIBUTION,
        "/project/security_groups" => ic::SHIELD_LOCK,
        "/project/floating_ips" | "/admin/floating_ips" => ic::INTERNET,
        "/project/trunks" | "/admin/trunks" => ic::FILES_DIGITAL,
        "/project/firewall" => ic::FIREWALL,
        "/project/qos" => ic::TACHOMETER,
        "/project/load_balancers" => ic::INTRANET,
        "/project/key_manager/secrets" => ic::KEY,
        "/project/key_manager/containers" => ic::FOLDER_ENCRYPTED,
        "/project/key_manager/orders" => ic::CLIPBOARD,
        "/project/stacks" => ic::BUILDING_TREE,
        "/project/resource_types" => ic::PUZZLE,
        "/project/template_versions" => ic::DOCUMENT_OTHER,
        "/project/template_generator" => ic::CODE_SQUARE,
        "/project/alarms" => ic::ALARM_LIGHT,
        "/admin/hypervisors" => ic::MICROCHIP,
        "/admin/stuck" => ic::ERROR_LIGHT,
        "/admin/unused" => ic::ARCHIVE,
        "/admin/aggregates" => ic::BUILDING_TREE,
        "/admin/flavors" | "/admin/defaults" => ic::CONTROLS,
        "/admin/volume_types" | "/admin/group_types" => ic::TAG,
        "/admin/storage_pools" => ic::DATABASE,
        "/admin/rbac_policies" => ic::SHIELD_CHECKED_OK,
        "/admin/metadata_defs" => ic::DATA,
        "/admin/info" => ic::INFORMATION,
        "/identity/domains" => ic::INTERNET,
        "/identity/projects" => ic::FOLDER,
        "/identity/users" => ic::USER_ACCOUNT,
        "/identity/groups" => ic::GROUP,
        "/identity/roles" => ic::SHIELD_CHECKED_OK,
        "/identity/application_credentials" => ic::KEY,
        _ => ic::CONTROLS,
    }
}

/// What to expect from a panel.
fn blurb(href: &str) -> Option<K> {
    Some(match href {
        "/project/instances" => K::BlurbInstances,
        "/project/images" => K::BlurbImages,
        "/project/key_pairs" => K::BlurbKeyPairs,
        "/project/server_groups" => K::BlurbServerGroups,
        "/project/volumes" => K::BlurbVolumes,
        "/project/snapshots" => K::BlurbSnapshots,
        "/project/backups" => K::BlurbBackups,
        "/project/volume_groups" => K::BlurbVolumeGroups,
        "/project/vg_snapshots" => K::BlurbGroupSnapshots,
        "/project/network_topology" => K::BlurbTopology,
        "/project/networks" => K::BlurbNetworks,
        "/project/routers" => K::BlurbRouters,
        "/project/security_groups" => K::BlurbSecurityGroups,
        "/project/floating_ips" => K::BlurbFloatingIps,
        "/project/trunks" => K::BlurbTrunks,
        "/project/firewall" => K::BlurbFirewall,
        "/project/qos" => K::BlurbQos,
        "/project/load_balancers" => K::BlurbLoadBalancers,
        "/project/key_manager/secrets" => K::BlurbSecrets,
        "/project/key_manager/containers" => K::BlurbContainers,
        "/project/key_manager/orders" => K::BlurbOrders,
        "/project/stacks" => K::BlurbStacks,
        "/project/resource_types" => K::BlurbResourceTypes,
        "/project/template_versions" => K::BlurbTemplateVersions,
        "/project/template_generator" => K::BlurbTemplateGenerator,
        "/project/alarms" => K::BlurbAlarms,
        "/admin/hypervisors" => K::BlurbHypervisors,
        "/admin/stuck" => K::BlurbStuckResources,
        "/admin/unused" => K::BlurbUnusedResources,
        "/admin/aggregates" => K::BlurbAggregates,
        "/admin/instances" => K::BlurbAdminInstances,
        "/admin/flavors" => K::BlurbFlavors,
        "/admin/images" => K::BlurbAdminImages,
        "/admin/volumes" => K::BlurbAdminVolumes,
        "/admin/snapshots" => K::BlurbAdminSnapshots,
        "/admin/volume_types" => K::BlurbVolumeTypes,
        "/admin/storage_pools" => K::BlurbStoragePools,
        "/admin/volume_groups" => K::BlurbAdminGroups,
        "/admin/vg_snapshots" => K::BlurbAdminGroupSnapshots,
        "/admin/group_types" => K::BlurbGroupTypes,
        "/admin/networks" => K::BlurbAdminNetworks,
        "/admin/routers" => K::BlurbAdminRouters,
        "/admin/floating_ips" => K::BlurbAdminFloatingIps,
        "/admin/trunks" => K::BlurbAdminTrunks,
        "/admin/rbac_policies" => K::BlurbRbacPolicies,
        "/admin/defaults" => K::BlurbDefaults,
        "/admin/metadata_defs" => K::BlurbMetadefs,
        "/admin/info" => K::BlurbSystemInfo,
        "/identity/domains" => K::BlurbDomains,
        "/identity/projects" => K::BlurbProjects,
        "/identity/users" => K::BlurbUsers,
        "/identity/groups" => K::BlurbGroups,
        "/identity/roles" => K::BlurbRoles,
        "/identity/application_credentials" => K::BlurbAppCredentials,
        _ => return None,
    })
}

/// What the section is for, under its title.
fn lead(label: K, admin: bool) -> K {
    match (label, admin) {
        (K::Compute, false) => K::LeadCompute,
        (K::Compute, true) => K::LeadAdminCompute,
        (K::VolumesGroup, _) => K::LeadVolumes,
        (K::VolumeAdminGroup, _) => K::LeadAdminVolumes,
        (K::NetworkGroup, false) => K::LeadNetwork,
        (K::NetworkGroup, true) => K::LeadAdminNetwork,
        (K::KeyManager, _) => K::LeadKeyManager,
        (K::Orchestration, _) => K::LeadOrchestration,
        (K::Monitoring, _) => K::LeadMonitoring,
        (K::Identity, _) => K::LeadIdentity,
        _ => K::LeadSystem,
    }
}

/// Every section's lead. The header lays them all out in one cell and shows the current one, so it
/// is as tall as the longest at any width and in either language: nothing below it moves when
/// switching sections or views.
const LEADS: [K; 11] = [
    K::LeadCompute,
    K::LeadVolumes,
    K::LeadNetwork,
    K::LeadKeyManager,
    K::LeadOrchestration,
    K::LeadMonitoring,
    K::LeadAdminCompute,
    K::LeadAdminVolumes,
    K::LeadAdminNetwork,
    K::LeadSystem,
    K::LeadIdentity,
];

/// Whether the panel at `href` lists rows to count (`fetch::panel_count` has an arm for it).
/// The others show no placeholder, which would only flash and vanish.
fn has_count(href: &str) -> bool {
    !(href.starts_with("/identity/")
        || matches!(
            href,
            "/project/network_topology"
                | "/project/api_access"
                | "/project/quotas"
                | "/project/resource_types"
                | "/project/template_versions"
                | "/project/template_generator"
                | "/admin/defaults"
                | "/admin/info"
        ))
}

/// A panel's row count: a placeholder until it arrives; nothing when it failed.
#[component]
fn CountChip(href: &'static str) -> impl IntoView {
    let i18n = use_i18n();
    let count = LocalResource::new(move || panel_count(href.to_string()));
    let placeholder = || view! { <span class="skeleton-chip" aria-hidden="true"></span> };
    view! {
        <span class="card-count">
            // Its own boundary: read under the page's, a full load shows no card until every count
            // has arrived.
            <Suspense fallback=placeholder>
                {move || match count.get() {
                    None => placeholder().into_any(),
                    Some(Ok(Some(c))) => view! { <span class="pill ok"><span class="pill-dot" aria-hidden="true"></span>{items_count(i18n.lang(), c.count, c.more)}</span> }.into_any(),
                    Some(_) => ().into_any(),
                }}
            </Suspense>
        </span>
    }
}

/// A section's page: the title, what it is for and a card per panel the region offers.
#[component]
pub fn SectionPage() -> impl IntoView {
    let i18n = use_i18n();
    let location = use_location();
    let dialogs = expect_context::<Dialogs>();
    let path = move || location.pathname.get();
    // Outside the reactive block below: the header reads it after a navigation has rebuilt that block.
    let title = Signal::derive(move || {
        nav::section(&path())
            .map(|g| i18n.t(g.label).to_string())
            .unwrap_or_default()
    });
    view! {
        <PageHeader title=title/>
        {move || nav::section(&path()).map(|group| {
            let dash = nav::dashboard(&path()).0;
            let admin = dash == K::Admin;
            let label = group.label;
            let panels = dialogs.caps.with(|c| group.visible(c)).unwrap_or_default();
            view! {
                <section class="section-hero">
                    <span class="section-hero-icon"><MisticaIcon paths=group_icon(label) size=32/></span>
                    <div class="section-hero-text">
                        {LEADS
                            .into_iter()
                            .map(|k| {
                                // The others only give the cell its height: hidden, also from screen readers.
                                let shown = k == lead(label, admin);
                                view! { <p class:current=shown>{move || i18n.t(k)}</p> }
                            })
                            .collect_view()}
                    </div>
                </section>
                <h2 class="section-title">{move || i18n.t(K::SectionFinds)}</h2>
                <div class="section-cards">
                    {panels.into_iter().map(|p| {
                        let (href, name) = (p.href, p.label);
                        view! {
                            <A href=href attr:class="section-card">
                                <span class="section-card-head">
                                    <span class="section-card-icon"><MisticaIcon paths=panel_icon(href) size=24/></span>
                                    <h3>{move || i18n.t(name)}</h3>
                                </span>
                                <p>{move || blurb(href).map(|k| i18n.t(k))}</p>
                                <span class="section-card-foot">
                                    {if has_count(href) {
                                        view! { <CountChip href=href/> }.into_any()
                                    } else {
                                        // Keeps *Open* at the right.
                                        view! { <span></span> }.into_any()
                                    }}
                                    <span class="section-card-go">
                                        {move || i18n.t(K::OpenPanel)}
                                        <svg aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none"
                                            stroke="currentColor" stroke-width="2"><path d="M5 12h14M13 6l6 6-6 6"></path></svg>
                                    </span>
                                </span>
                            </A>
                        }
                    }).collect_view()}
                </div>
            }
        })}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_panels_with_rows_get_a_count_placeholder() {
        assert!(has_count("/project/instances"));
        assert!(has_count("/admin/networks"));
        assert!(!has_count("/project/network_topology"));
        assert!(!has_count("/identity/users"));
    }

    /// Every panel a section lists has a description, so no card is left bare.
    #[test]
    fn every_panel_of_a_section_has_a_description() {
        for dash in [K::Project, K::Admin, K::Identity] {
            for p in nav::sections(dash).iter().flat_map(|g| g.panels) {
                assert!(blurb(p.href).is_some(), "{}", p.href);
            }
        }
    }

    /// The header is sized by `LEADS`, so a lead missing from it would leave its section blank.
    #[test]
    fn every_section_lead_sizes_the_header() {
        for dash in [K::Project, K::Admin, K::Identity] {
            for g in nav::sections(dash) {
                assert!(LEADS.contains(&lead(g.label, dash == K::Admin)));
            }
        }
    }
}
