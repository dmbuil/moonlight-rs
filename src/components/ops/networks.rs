//! Networks, subnets, ports and RBAC policies.

use super::*;
use crate::components::controls::RadioStyle;
use crate::components::dialog::{FieldWidth, Look};

/// Subnet fields, prefilled from `[network]` (DNS servers, IPv6 on or off).
fn subnet_fields(
    lang: Lang,
    when: Option<(&'static str, &'static str)>,
    net: &crate::prefs::NetworkPrefs,
) -> Vec<Field> {
    let tr = |k| t(lang, k).to_string();
    let versions: &[&str] = if net.enable_ipv6 { &["4", "6"] } else { &["4"] };
    let ip_versions = Source::Static(versions.iter().map(|v| (v.to_string(), format!("IPv{v}"))).collect());
    let w = |f: Field| match when {
        Some((a, b)) => f.when(a, b),
        None => f,
    };
    vec![
        w(Field::text("subnet_name", tr(K::SubnetName))
            .floating()
            .width(FieldWidth::L)),
        w(Field::text("cidr", tr(K::NetworkAddress))
            .help("192.168.0.0/24")
            .tip(tr(K::TipSubnetCidr))
            .required()
            .floating()
            .half()),
        w(Field::select("ip_version", tr(K::IpVersion), ip_versions)
            .value("4")
            .required()
            .look(Look::Radios(RadioStyle::Chips))
            .half()),
        w(Field::text("gateway", tr(K::GatewayIp))
            .help(tr(K::GatewayAuto))
            .tip(tr(K::TipGatewayIp))
            .floating()
            .half()
            // A ticked *Disable Gateway* takes the address out of play (and of the request).
            .show_if(|v| v.get("no_gateway").map(String::as_str) != Some("true"))),
        w(Field::check("no_gateway", tr(K::DisableGateway), false)
            .look(Look::Switch)
            .half()),
        w(Field::check("dhcp", tr(K::EnableDhcp), true)
            .tip(tr(K::TipEnableDhcp))
            .look(Look::Switch)
            .half()
            .new_line()),
        // Horizon shows the mode only for IPv6 subnets.
        w(Field::select("ipv6_modes", tr(K::Ipv6Modes), ipv6_mode_options(lang))
            .value(IPV6_MODES[0])
            .tip(tr(K::TipIpv6Mode))
            .floating()
            .half()
            .show_if(|v| v.get("ip_version").map(String::as_str) == Some("6"))),
        w(Field::area("pools", tr(K::AllocationPools))
            .help(tr(K::PoolsHelp))
            .tip(tr(K::TipAllocationPools))
            .half()
            .new_line()),
        w(Field::area("dns", tr(K::DnsNameServers))
            .help(tr(K::OnePerLine))
            .tip(tr(K::TipDnsServers))
            .value(net.default_dns_nameservers.join("\n"))
            .half()),
        w(Field::area("host_routes", tr(K::HostRoutes))
            .help(tr(K::HostRoutesHelp))
            .tip(tr(K::TipHostRoutes))
            .width(FieldWidth::L)),
    ]
}

/// The two subnet steps shared by both *Create Network* wizards and *Create Subnet*; with
/// `enabled`, they switch off while the network gets no subnet.
fn subnet_steps(lang: Lang, enabled: Option<fn(&Vals) -> bool>) -> Vec<Step> {
    let tr = |k| t(lang, k).to_string();
    let on = |s: Step| match enabled {
        Some(f) => s.enabled_if(f),
        None => s,
    };
    vec![
        on(Step::new(
            tr(K::Subnet),
            &["subnet_name", "cidr", "ip_version", "gateway", "no_gateway"],
        )
        .help(tr(K::SubnetStepHelp))),
        on(Step::new(
            tr(K::StepSubnetDetails),
            &["dhcp", "ipv6_modes", "pools", "dns", "host_routes"],
        )
        .help(tr(K::SubnetDetailsHelp))),
    ]
}

/// Horizon's five *IPv6 Address Configuration Mode* choices, translated.
fn ipv6_mode_options(lang: Lang) -> Source {
    let keys = [
        K::Ipv6ModeNone,
        K::Ipv6ModeSlaacRouter,
        K::Ipv6ModeSlaacExternal,
        K::Ipv6ModeStateful,
        K::Ipv6ModeStateless,
    ];
    Source::Static(
        IPV6_MODES
            .iter()
            .zip(keys)
            .map(|(v, k)| (v.to_string(), t(lang, k).to_string()))
            .collect(),
    )
}

/// `[network] allowed_private_subnet_cidr` / `enable_ipv6`, before submitting
/// (the server checks again). Skipped when the network dialog creates no subnet.
fn subnet_check(
    lang: Lang,
    net: crate::prefs::NetworkPrefs,
) -> impl Fn(&Vals, &Sets) -> Vec<(&'static str, String)> + Send + Sync + 'static {
    move |v, _| {
        let cidr = v.get("cidr").map(|c| c.trim()).unwrap_or_default();
        if v.get("with_subnet").map(String::as_str) == Some("false") || cidr.is_empty() {
            return vec![];
        }
        match net.check_subnet(cidr) {
            Ok(()) => vec![],
            Err(issue) => vec![("cidr", crate::i18n::subnet_issue(lang, &issue))],
        }
    }
}

/// The *Allocation Pools* box: one `start,end` per line.
fn pool_lines(v: &Values, lang: Lang) -> Result<Vec<(String, String)>, String> {
    v.lines("pools")
        .into_iter()
        .map(|l| match l.split_once(',') {
            Some((a, z)) => Ok((a.trim().to_string(), z.trim().to_string())),
            None => Err(format!("{}: \"{l}\"", t(lang, K::AllocationPools))),
        })
        .collect()
}

/// The *Host Routes* box: one `destination,next hop` per line.
fn route_lines(v: &Values, lang: Lang) -> Result<Vec<(String, String)>, String> {
    v.lines("host_routes")
        .into_iter()
        .map(|l| match l.split_once(',') {
            Some((dest, hop)) => validate_route(dest, hop).map_err(|e| format!("{}: {e}", t(lang, K::HostRoutes))),
            None => Err(format!("{}: \"{l}\"", t(lang, K::HostRoutes))),
        })
        .collect()
}

/// The subnet of [`subnet_fields`] (*Create Network*, Admin *Create Network* and *Create
/// Subnet*): allocation pools and host routes one per line, `a,b`; a line that does not parse
/// names its field.
fn subnet_spec(v: &Values, lang: Lang) -> Result<SubnetSpec, String> {
    let pools = pool_lines(v, lang)?;
    let ip_version = if v.get("ip_version") == "6" { 6 } else { 4 };
    let (ipv6_ra_mode, ipv6_address_mode) = if ip_version == 6 {
        ipv6_modes(&v.opt("ipv6_modes").unwrap_or_else(|| IPV6_MODES[0].into()))?
    } else {
        (None, None)
    };
    let host_routes = route_lines(v, lang)?;
    Ok(SubnetSpec {
        name: v.get("subnet_name"),
        cidr: req(v, "cidr", K::NetworkAddress, lang)?,
        ip_version,
        gateway_ip: if v.flag("no_gateway") {
            Some(String::new())
        } else {
            v.opt("gateway")
        },
        enable_dhcp: v.flag("dhcp"),
        dns_nameservers: v.lines("dns"),
        allocation_pools: pools,
        ipv6_ra_mode,
        ipv6_address_mode,
        host_routes,
    })
}

/// The *MTU* of both *Create Network* dialogs.
fn mtu_field(lang: Lang) -> Field {
    Field::number("mtu", t(lang, K::Mtu), 68)
        .help(t(lang, K::MtuHelp))
        .tip(t(lang, K::TipMtu))
        .floating()
        .width(FieldWidth::Xs)
        .new_line()
}

/// *Create Network*: the network, then an optional subnet (wizard).
pub fn create_network_dialog(lang: Lang) -> Dialog {
    let tr = |k| t(lang, k).to_string();
    let mut fields = vec![
        Field::check("admin_up", tr(K::EnableAdminState), true).look(Look::Switch),
        Field::text("name", tr(K::NetworkName)).floating().width(FieldWidth::L),
        Field::check("with_subnet", tr(K::WithSubnet), true).look(Look::Switch),
    ];
    // Admins only, as `run_action` enforces.
    if needs::ADMIN.met(&crate::components::dialog::caps()) {
        fields.push(mtu_field(lang));
    }
    let net = crate::components::dialog::prefs().network;
    fields.extend(subnet_fields(lang, Some(("with_subnet", "true")), &net));
    let with_subnet: fn(&Vals) -> bool = |v| v.get("with_subnet").map(String::as_str) == Some("true");
    Dialog::form(tr(K::CreateNetwork), tr(K::CreateNetwork), fields, move |v| {
        Ok(OsAction::NetworkCreate {
            name: v.get("name"),
            admin_up: v.flag("admin_up"),
            mtu: num_of::<u32>(v, "mtu", K::Mtu, lang)?,
            subnet: if v.flag("with_subnet") {
                Some(subnet_spec(v, lang)?)
            } else {
                None
            },
        })
    })
    // Horizon's three steps; the subnet ones switch off without a subnet.
    .wizard(
        [
            vec![Step::new(tr(K::Network), &["name", "admin_up", "with_subnet", "mtu"]).help(tr(K::NetworkStepHelp))],
            subnet_steps(lang, Some(with_subnet)),
        ]
        .concat(),
    )
    .check(subnet_check(lang, net))
}

/// Admin › Networks' *Create Network*: Horizon's admin form (the
/// owner project, the provider attributes, *Shared*, *External*), then the same
/// optional subnet steps as Project's.
pub fn admin_create_network_dialog(lang: Lang) -> Dialog {
    let tr = |k| t(lang, k).to_string();
    // `[network] supported_provider_types` / `segmentation_id_range` (Horizon's).
    let provider_types = crate::components::dialog::prefs().network.provider_types();
    let types: Vec<&str> = provider_types.iter().map(|(t, _)| t.as_str()).collect();
    // Horizon: a physical network for flat and VLAN, a segmentation ID for the
    // tunnelled types and VLAN.
    let physical: fn(&Vals) -> bool = |v| matches!(v.get("provider_type").map(String::as_str), Some("flat" | "vlan"));
    let segmented: fn(&Vals) -> bool = |v| {
        matches!(
            v.get("provider_type").map(String::as_str),
            Some("vlan" | "gre" | "vxlan" | "geneve")
        )
    };
    let mut fields = vec![
        Field::check("admin_up", tr(K::EnableAdminState), true).look(Look::Switch),
        Field::text("name", tr(K::NetworkName)).floating().width(FieldWidth::L),
        Field::check("with_subnet", tr(K::WithSubnet), true).look(Look::Switch),
        Field::select("project_id", tr(K::Project), Source::Set(ChoiceSet::AllProjects))
            .required()
            .empty_label(tr(K::SelectProject))
            .floating()
            .half(),
        // Horizon preselects the first type, *Local*.
        Field::select("provider_type", tr(K::ProviderNetworkType), options_raw(&types))
            .value(types[0])
            .help(tr(K::ProviderNetworkTypeHelp))
            .tip(tr(K::TipProviderType))
            .required()
            .floating()
            .half(),
        Field::text("physical_network", tr(K::PhysicalNetwork))
            .help("physnet1")
            .tip(tr(K::TipPhysicalNetwork))
            .show_if(physical)
            .required()
            .floating()
            .half()
            .new_line(),
        Field::number("segmentation_id", tr(K::SegmentationId), 1)
            .help(tr(K::SegmentationIdHelp))
            .show_if(segmented)
            .floating()
            .half(),
        mtu_field(lang),
    ];
    // Horizon's *Availability Zone Hints*, only where Neutron schedules by zone.
    let zones = needs::NETWORK_AZ.met(&crate::components::dialog::caps());
    if zones {
        fields.push(
            Field::multi("az_hints", tr(K::AzHints), Source::Set(ChoiceSet::NetworkZones))
                .help(tr(K::AzHintsHelp))
                .hide_when_empty(),
        );
    }
    fields.extend([
        Field::check("shared", tr(K::Shared), false)
            .tip(tr(K::TipNetworkShared))
            .look(Look::Switch)
            .half(),
        Field::check("external", tr(K::ExternalNetwork), false)
            .tip(tr(K::TipNetworkExternal))
            .look(Look::Switch)
            .half(),
    ]);
    let net = crate::components::dialog::prefs().network;
    fields.extend(subnet_fields(lang, Some(("with_subnet", "true")), &net));
    let with_subnet: fn(&Vals) -> bool = |v| v.get("with_subnet").map(String::as_str) == Some("true");
    Dialog::form(tr(K::CreateNetwork), tr(K::CreateNetwork), fields, move |v| {
        let mtu = num_of::<u32>(v, "mtu", K::Mtu, lang)?;
        let segmentation_id = num_of::<u32>(v, "segmentation_id", K::SegmentationId, lang)?;
        let provider = ProviderNetwork {
            network_type: req(v, "provider_type", K::ProviderNetworkType, lang)?,
            physical_network: v.opt("physical_network"),
            segmentation_id,
        };
        provider.validate(&provider_types)?;
        Ok(OsAction::AdminNetworkCreate(Box::new(AdminNetworkSpec {
            name: v.get("name"),
            project_id: req(v, "project_id", K::Project, lang)?,
            provider: Some(provider),
            admin_up: v.flag("admin_up"),
            shared: v.flag("shared"),
            external: v.flag("external"),
            mtu,
            az_hints: v.list("az_hints"),
            subnet: if v.flag("with_subnet") {
                Some(subnet_spec(v, lang)?)
            } else {
                None
            },
        })))
    })
    .wizard(
        [
            vec![
                // Horizon's order: the subnet checkbox, then the zone hints and the MTU.
                Step::new(
                    tr(K::Network),
                    &[
                        "name",
                        "project_id",
                        "provider_type",
                        "physical_network",
                        "segmentation_id",
                        "admin_up",
                        "shared",
                        "external",
                        "with_subnet",
                        "az_hints",
                        "mtu",
                    ],
                )
                .help(tr(K::AdminNetworkStepHelp)),
            ],
            subnet_steps(lang, Some(with_subnet)),
        ]
        .concat(),
    )
    .check(subnet_check(lang, net))
}

/// Admin › RBAC Policies' *Create RBAC Policy*, Horizon's form:
/// *Target Project* (`*` = every project), *Action and Object Type*, then the
/// network or the QoS policy it shares. *Shared QoS Policy* needs Neutron's `qos`.
pub fn create_rbac_policy_dialog(lang: Lang) -> Dialog {
    let tr = |k| t(lang, k).to_string();
    let mut kinds = vec![
        ("shared_network", K::SharedNetwork),
        ("external_network", K::ExternalNetwork),
    ];
    if Requires::NetExt("qos").met(&crate::components::dialog::caps()) {
        kinds.push(("shared_qos_policy", K::SharedQosPolicy));
    }
    let network: fn(&Vals) -> bool = |v| {
        matches!(
            v.get("kind").map(String::as_str),
            Some("shared_network" | "external_network")
        )
    };
    let fields = vec![
        Field::select(
            "target_project",
            tr(K::TargetProject),
            Source::Set(ChoiceSet::RbacTargets),
        )
        .help(tr(K::RbacTargetHelp))
        .required()
        .empty_label(tr(K::SelectChoice)),
        Field::select("kind", tr(K::ActionObjectType), options(&kinds, lang))
            .required()
            .empty_label(tr(K::SelectChoice)),
        Field::select("network_id", tr(K::Network), Source::Set(ChoiceSet::AllNetworks))
            .show_if(network)
            .required()
            .empty_label(tr(K::SelectChoice)),
        Field::select(
            "qos_policy_id",
            tr(K::QosPolicy),
            Source::Set(ChoiceSet::AllQosPolicies),
        )
        .when("kind", "shared_qos_policy")
        .required()
        .empty_label(tr(K::SelectChoice)),
    ];
    Dialog::form(tr(K::CreateRbacPolicy), tr(K::CreateRbacPolicy), fields, move |v| {
        let kind = req(v, "kind", K::ActionObjectType, lang)?;
        let (object_type, _) = rbac_kind(&kind)?;
        let object_id = if object_type == "qos_policy" {
            req(v, "qos_policy_id", K::QosPolicy, lang)?
        } else {
            req(v, "network_id", K::Network, lang)?
        };
        Ok(OsAction::RbacPolicyCreate {
            kind,
            object_id,
            target_project: req(v, "target_project", K::TargetProject, lang)?,
        })
    })
}

/// Horizon's *Update RBAC Policy*: only the target project changes (`*` = every
/// project), preselected with the current one.
pub fn edit_rbac_policy_dialog(lang: Lang, r: &RbacPolicyRow) -> Dialog {
    let id = r.id.clone();
    let target = Field::select(
        "target_project",
        t(lang, K::TargetProject),
        Source::Set(ChoiceSet::RbacTargets),
    )
    .value(r.target_id.clone())
    .help(t(lang, K::RbacTargetHelp))
    .required();
    Dialog::form(
        t(lang, K::UpdateRbacPolicy),
        t(lang, K::SaveChanges),
        vec![target],
        move |v| {
            Ok(OsAction::RbacPolicyUpdate {
                id: id.clone(),
                target_project: req(v, "target_project", K::TargetProject, lang)?,
            })
        },
    )
}

/// An RBAC policy's row menu, as Horizon's: *Edit Policy*, *Delete RBAC Policy*.
pub fn rbac_policy_items(lang: Lang, r: &RbacPolicyRow) -> Vec<MenuItem> {
    let row = r.clone();
    let (id, label) = (
        r.id.clone(),
        format!("{} {} → {}", r.object_type, r.object.name, r.target),
    );
    vec![
        MenuItem::dialog(t(lang, K::EditPolicy), move || edit_rbac_policy_dialog(lang, &row)),
        MenuItem::danger(t(lang, K::DeleteRbacPolicy), move || {
            Dialog::confirm(
                lang,
                t(lang, K::DeleteRbacPolicy),
                label.clone(),
                OsAction::RbacPolicyDelete { id: id.clone() },
            )
        }),
    ]
}

/// *Create Subnet* on `network_id`.
pub fn create_subnet_dialog(lang: Lang, network_id: &str) -> Dialog {
    let n = network_id.to_string();
    let net = crate::components::dialog::prefs().network;
    Dialog::form(
        t(lang, K::CreateSubnet),
        t(lang, K::CreateSubnet),
        subnet_fields(lang, None, &net),
        move |v| {
            Ok(OsAction::SubnetCreate {
                network_id: n.clone(),
                spec: subnet_spec(v, lang)?,
            })
        },
    )
    // The same two steps as *Create Network*, so both feel alike.
    .wizard(subnet_steps(lang, None))
    .check(subnet_check(lang, net))
}

/// *Add DHCP Agent* on the network's *DHCP Agents* tab; `others` are the agents not hosting it.
pub fn add_dhcp_agent_dialog(lang: Lang, network_id: &str, others: &[NetworkAgent]) -> Dialog {
    let n = network_id.to_string();
    let options = others
        .iter()
        .map(|a| (a.id.clone(), a.host.clone()))
        .collect::<Vec<_>>();
    Dialog::form(
        t(lang, K::AddDhcpAgent),
        t(lang, K::AddDhcpAgent),
        vec![Field::select("agent", t(lang, K::NewAgent), Source::Static(options)).required()],
        move |v| {
            Ok(OsAction::NetworkAddDhcpAgent {
                id: v.get("agent"),
                network_id: n.clone(),
            })
        },
    )
}

/// A DHCP agent's row menu on a network: *Remove DHCP Agent*.
pub fn dhcp_agent_items(lang: Lang, network_id: &str, a: &NetworkAgent) -> Vec<MenuItem> {
    let (id, host, network_id) = (a.id.clone(), a.host.clone(), network_id.to_string());
    vec![MenuItem::danger(t(lang, K::RemoveDhcpAgent), move || {
        Dialog::confirm(
            lang,
            t(lang, K::RemoveDhcpAgent),
            host.clone(),
            OsAction::NetworkRemoveDhcpAgent {
                id: id.clone(),
                network_id: network_id.clone(),
            },
        )
    })]
}

/// Nothing for other projects' (external, shared) networks, like Horizon.
pub fn network_items(lang: Lang, net: &NetworkRow) -> Vec<MenuItem> {
    if !net.owned {
        return Vec::new();
    }
    network_menu(lang, net, false)
}

/// Admin › Networks' row menu: every project's network, as
/// Horizon's admin table: *Edit Network*, *Create Subnet*, *Delete Network*.
pub fn admin_network_items(lang: Lang, net: &NetworkRow) -> Vec<MenuItem> {
    network_menu(lang, net, true)
}

/// Horizon's admin *Edit Network*: name, admin state, *Shared*, *External
/// Network*. The provider attributes are shown above the fields, read-only:
/// Horizon doesn't edit them either, and ML2 refuses to change them.
pub fn admin_edit_network_dialog(lang: Lang, net: &NetworkRow) -> Dialog {
    let id = net.id.clone();
    let mut d = Dialog::form(
        t(lang, K::EditNetwork),
        t(lang, K::Save),
        vec![
            Field::text("name", t(lang, K::NetworkName)).value(net.name.clone()),
            Field::check("admin_up", t(lang, K::EnableAdminState), net.admin_up),
            Field::check("shared", t(lang, K::Shared), net.shared),
            Field::check("external", t(lang, K::ExternalNetwork), net.external),
        ],
        move |v| {
            Ok(OsAction::AdminNetworkUpdate {
                id: id.clone(),
                name: v.get("name"),
                admin_up: v.flag("admin_up"),
                shared: v.flag("shared"),
                external: v.flag("external"),
            })
        },
    );
    if let Some(p) = &net.provider {
        d.intro = vec![crate::i18n::provider_summary(lang, p)];
    }
    d
}

/// A network's menu. `admin`: Horizon's admin edit and no *Create Port*
/// (Admin › Networks); else Project's edit and *Create Port*.
fn network_menu(lang: Lang, net: &NetworkRow, admin: bool) -> Vec<MenuItem> {
    let (id, name, admin_up) = (net.id.as_str(), net.name.as_str(), net.admin_up);
    let (i, n) = (id.to_string(), name.to_string());
    let row = net.clone();
    let mut items = vec![MenuItem::dialog(t(lang, K::EditNetwork), move || {
        if admin {
            return admin_edit_network_dialog(lang, &row);
        }
        let i = i.clone();
        Dialog::form(
            t(lang, K::EditNetwork),
            t(lang, K::Save),
            vec![
                Field::text("name", t(lang, K::NetworkName)).value(n.clone()),
                Field::check("admin_up", t(lang, K::EnableAdminState), admin_up),
            ],
            move |v| {
                Ok(OsAction::NetworkUpdate {
                    id: i.clone(),
                    name: v.get("name"),
                    admin_up: v.flag("admin_up"),
                })
            },
        )
    })];
    let i = id.to_string();
    items.push(MenuItem::dialog(t(lang, K::CreateSubnet), move || {
        create_subnet_dialog(lang, &i)
    }));
    if !admin {
        let i = id.to_string();
        items.push(MenuItem::dialog(t(lang, K::CreatePort), move || {
            create_port_dialog(lang, &i)
        }));
    }
    let (i, n) = (id.to_string(), name.to_string());
    items.push(MenuItem::danger(t(lang, K::DeleteNetwork), move || {
        Dialog::confirm(
            lang,
            t(lang, K::DeleteNetwork),
            n.clone(),
            OsAction::NetworkDelete { id: i.clone() },
        )
    }));
    items
}

/// A subnet row's menu (edit, delete).
pub fn subnet_items(lang: Lang, s: &SubnetRow) -> Vec<MenuItem> {
    subnet_menu(lang, s, None)
}

/// The subnet detail page's menu: the same, going to its network after deleting.
pub fn subnet_detail_items(lang: Lang, s: &SubnetRow) -> Vec<MenuItem> {
    subnet_menu(lang, s, Some(network_page(&s.network_id)))
}

/// A network's detail page.
fn network_page(id: &str) -> String {
    format!("/project/networks/{id}")
}

/// *Edit Subnet*, filled with the subnet's values. The network address and IP version can't
/// change in Neutron. Gateway, pools and routes are sent only when edited.
fn edit_subnet_dialog(lang: Lang, s: &SubnetRow) -> Dialog {
    let tr = |k| t(lang, k).to_string();
    let lines = |pairs: &[(String, String)]| {
        pairs
            .iter()
            .map(|(a, b)| format!("{a},{b}"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let row = s.clone();
    Dialog::form(
        tr(K::EditSubnet),
        tr(K::Save),
        vec![
            Field::text("name", tr(K::SubnetName)).value(s.name.clone()),
            Field::text("gateway", tr(K::GatewayIp))
                .value(s.gateway_ip.clone().unwrap_or_default())
                .required()
                .tip(tr(K::TipGatewayIp))
                .show_if(|v| v.get("no_gateway").map(String::as_str) != Some("true")),
            Field::check("no_gateway", tr(K::DisableGateway), s.gateway_ip.is_none()),
            Field::check("dhcp", tr(K::EnableDhcp), s.enable_dhcp).tip(tr(K::TipEnableDhcp)),
            Field::area("pools", tr(K::AllocationPools))
                .value(lines(&s.allocation_pools))
                .help(tr(K::PoolsHelp))
                .tip(tr(K::TipAllocationPools)),
            Field::area("dns", tr(K::DnsNameServers))
                .value(s.dns_nameservers.join("\n"))
                .help(tr(K::OnePerLine))
                .tip(tr(K::TipDnsServers)),
            Field::area("host_routes", tr(K::HostRoutes))
                .value(lines(&s.host_routes))
                .help(tr(K::HostRoutesHelp))
                .tip(tr(K::TipHostRoutes)),
        ],
        move |v| {
            let gateway = if v.flag("no_gateway") {
                String::new()
            } else {
                req(v, "gateway", K::GatewayIp, lang)?
            };
            let pools = pool_lines(v, lang)?;
            let routes = route_lines(v, lang)?;
            Ok(OsAction::SubnetUpdate {
                id: row.id.clone(),
                name: v.get("name"),
                enable_dhcp: v.flag("dhcp"),
                dns_nameservers: v.lines("dns"),
                gateway_ip: (gateway != row.gateway_ip.as_deref().unwrap_or_default()).then_some(gateway),
                allocation_pools: (pools != row.allocation_pools).then_some(pools),
                host_routes: (routes != row.host_routes).then_some(routes),
            })
        },
    )
}

/// `back`: where a delete goes from the subnet's own page, `None` on a row.
fn subnet_menu(lang: Lang, s: &SubnetRow, back: Option<String>) -> Vec<MenuItem> {
    let row = s.clone();
    let mut items = vec![MenuItem::dialog(t(lang, K::EditSubnet), move || {
        edit_subnet_dialog(lang, &row)
    })];
    let (i, n) = (s.id.clone(), s.name.clone());
    items.push(MenuItem::danger(t(lang, K::DeleteSubnet), move || {
        let d = Dialog::confirm(
            lang,
            t(lang, K::DeleteSubnet),
            n.clone(),
            OsAction::SubnetDelete { id: i.clone() },
        );
        going_to(d, back.as_deref())
    }));
    items
}

/// Horizon's *Create Port* on `network_id`, two steps. *Info*: name, admin state, device ID and
/// owner, MAC address, subnet and fixed IP, VNIC type (needs `binding`) and port security (needs
/// `port-security`); *Security Groups*, open while port security is on. Blank fields aren't
/// sent, so Neutron's defaults apply; no group picked means the project's `default` one.
pub fn create_port_dialog(lang: Lang, network_id: &str) -> Dialog {
    let n = network_id.to_string();
    let caps = caps();
    // The switches lead the step, then the name; related fields share a line.
    let mut fields = vec![
        Field::check("admin_up", t(lang, K::EnableAdminState), true)
            .look(Look::Switch)
            .half(),
    ];
    let mut info = vec![
        "admin_up",
        "port_security",
        "name",
        "vnic_type",
        "mac",
        "device_id",
        "device_owner",
        "subnet",
        "fixed_ip",
    ];
    if needs::PORT_SECURITY.met(&caps) {
        fields.push(super::instances::port_security_field(lang, true));
    } else {
        info.retain(|f| *f != "port_security");
    }
    fields.push(Field::text("name", t(lang, K::Name)).floating().width(FieldWidth::L));
    if needs::PORT_BINDING.met(&caps) {
        fields.push(super::instances::vnic_type_field(lang, None));
    } else {
        info.retain(|f| *f != "vnic_type");
    }
    fields.extend([
        Field::text("mac", t(lang, K::MacAddress))
            .help(t(lang, K::MacAddressHelp))
            .floating()
            .half(),
        Field::text("device_id", t(lang, K::DeviceId))
            .tip(t(lang, K::TipPortDevice))
            .floating()
            .half()
            .new_line(),
        Field::text("device_owner", t(lang, K::DeviceOwner))
            .tip(t(lang, K::TipPortDevice))
            .floating()
            .half(),
        // The network's own subnets (first cell of a `Subnets` choice is its network).
        Field::select("subnet", t(lang, K::Subnet), Source::Of(ChoiceSet::Subnets, n.clone()))
            .help(t(lang, K::PortSubnetHelp))
            .floating()
            .searchable()
            .half()
            .new_line(),
        Field::text("fixed_ip", t(lang, K::FixedIpOptional)).floating().half(),
    ]);
    fields.push(super::instances::port_groups_field(lang));
    let steps = vec![
        Step::new(t(lang, K::StepInfo), &info).help(t(lang, K::CreatePortInfoHelp)),
        Step::new(t(lang, K::SecurityGroups), &["groups"])
            .help(t(lang, K::CreatePortGroupsHelp))
            .enabled_if(super::instances::port_groups_on),
    ];
    Dialog::form(t(lang, K::CreatePort), t(lang, K::CreatePort), fields, move |v| {
        // A field the cloud doesn't offer, or the switched-off groups step, isn't submitted.
        let groups = v.list("groups");
        Ok(OsAction::PortCreate {
            network_id: n.clone(),
            name: v.get("name"),
            admin_up: v.flag("admin_up"),
            fixed_ip: v.opt("fixed_ip"),
            subnet_id: v.opt("subnet"),
            mac_address: v.opt("mac"),
            device_id: v.opt("device_id"),
            device_owner: v.opt("device_owner"),
            vnic_type: v.opt("vnic_type"),
            port_security: v.0.contains_key("port_security").then(|| v.flag("port_security")),
            security_group_ids: (!groups.is_empty()).then_some(groups),
        })
    })
    .wizard(steps)
    .sized(DialogSize::Medium)
}

/// Whether *Delete Port* is offered for `p`. Ports that Neutron or Octavia manage are not: a
/// router's interface or gateway (`network:router_*`, removed from the router instead; Neutron
/// refuses the `DELETE`), the DHCP port (`network:dhcp`, recreated by the agent) and a load
/// balancer's VIP (`Octavia`, whose deletion breaks the load balancer). Horizon hides it for
/// `network:*` owners too.
pub fn port_deletable(p: &PortRow) -> bool {
    !p.device_owner
        .as_deref()
        .is_some_and(|o| o.starts_with("network:") || o == "Octavia")
}

/// A port row's menu: *Edit Port*, and *Delete Port* when [`port_deletable`].
pub fn port_items(lang: Lang, p: &PortRow) -> Vec<MenuItem> {
    port_menu(lang, p, None)
}

/// The port detail page's menu: the same, going to its network after deleting.
pub fn port_detail_items(lang: Lang, p: &PortRow) -> Vec<MenuItem> {
    port_menu(lang, p, Some(network_page(&p.network_id)))
}

/// `d`, going to `back` after a delete when there is one.
fn going_to(d: Dialog, back: Option<&str>) -> Dialog {
    match back {
        Some(href) => d.then_go(href),
        None => d,
    }
}

/// `back` as in [`subnet_menu`].
fn port_menu(lang: Lang, p: &PortRow, back: Option<String>) -> Vec<MenuItem> {
    let (i, settings) = (p.id.clone(), p.settings());
    let mut items = vec![MenuItem::dialog(t(lang, K::EditPort), move || {
        edit_port_dialog(lang, &i, &settings, false)
    })];
    if !port_deletable(p) {
        return items;
    }
    let (i, label) = (
        p.id.clone(),
        if p.name.is_empty() {
            p.id.clone()
        } else {
            p.name.clone()
        },
    );
    items.push(MenuItem::danger(t(lang, K::DeletePort), move || {
        let d = Dialog::confirm(
            lang,
            t(lang, K::DeletePort),
            label.clone(),
            OsAction::PortDelete { id: i.clone() },
        );
        going_to(d, back.as_deref())
    }));
    items
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;
    use crate::components::dialog::Kind;

    #[test]
    fn deleting_from_a_subnets_own_page_goes_to_its_network() {
        let s = SubnetRow {
            id: "s1".into(),
            name: "sub".into(),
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
        let label = t(Lang::EnUs, K::DeleteSubnet);
        let page = dialog_of(&subnet_detail_items(Lang::EnUs, &s), label);
        assert_eq!(page.then_go.as_deref(), Some("/project/networks/n1"));
        assert_eq!(dialog_of(&subnet_items(Lang::EnUs, &s), label).then_go, None);
        // Only the delete goes anywhere.
        let edit = dialog_of(&subnet_detail_items(Lang::EnUs, &s), t(Lang::EnUs, K::EditSubnet));
        assert_eq!(edit.then_go, None);
    }

    #[test]
    fn edit_subnet_is_filled_and_sends_only_what_changed() {
        let s = SubnetRow {
            id: "s1".into(),
            name: "sub".into(),
            network_id: "n1".into(),
            network_name: None,
            cidr: "10.0.0.0/24".into(),
            ip_version: 4,
            gateway_ip: Some("10.0.0.1".into()),
            enable_dhcp: true,
            allocation_pools: vec![("10.0.0.2".into(), "10.0.0.254".into())],
            dns_nameservers: vec![],
            host_routes: vec![("10.9.0.0/16".into(), "10.0.0.1".into())],
            description: None,
        };
        let d = edit_subnet_dialog(Lang::EnUs, &s);
        let untouched: Vec<(&str, &str)> = d.fields.iter().map(|f| (f.name, f.default.as_str())).collect();
        let sent = |changes: &[(&str, &str)]| {
            let mut all = untouched.clone();
            all.retain(|(k, _)| !changes.iter().any(|(c, _)| c == k));
            all.extend_from_slice(changes);
            (d.build)(&vals(&all))
        };
        let Ok(OsAction::SubnetUpdate {
            gateway_ip,
            allocation_pools,
            host_routes,
            ..
        }) = sent(&[("name", "renamed")])
        else {
            panic!()
        };
        assert_eq!((gateway_ip, allocation_pools, host_routes), (None, None, None));
        let Ok(OsAction::SubnetUpdate {
            gateway_ip,
            allocation_pools,
            host_routes,
            ..
        }) = sent(&[("no_gateway", "true"), ("pools", ""), ("host_routes", "")])
        else {
            panic!()
        };
        assert_eq!(
            (gateway_ip, allocation_pools, host_routes),
            (Some(String::new()), Some(vec![]), Some(vec![]))
        );
        assert!(sent(&[("gateway", "")]).is_err(), "a gateway left on needs an address");
        assert!(sent(&[("pools", "10.0.0.2")]).is_err());
        assert!(sent(&[("host_routes", "10.9.0.0/16")]).is_err());
    }

    #[test]
    fn create_port_sends_only_what_was_filled() {
        let d = create_port_dialog(Lang::EnUs, "n1");
        let names: Vec<&str> = d.fields.iter().map(|f| f.name).collect();
        for f in [
            "mac",
            "device_id",
            "device_owner",
            "subnet",
            "fixed_ip",
            "vnic_type",
            "port_security",
            "groups",
        ] {
            assert!(names.contains(&f), "{f} in {names:?}");
        }
        assert_eq!(
            (d.build)(&vals(&[("name", "p"), ("admin_up", "true"), ("port_security", "true")])).unwrap(),
            OsAction::PortCreate {
                network_id: "n1".into(),
                name: "p".into(),
                admin_up: true,
                fixed_ip: None,
                subnet_id: None,
                mac_address: None,
                device_id: None,
                device_owner: None,
                vnic_type: None,
                port_security: Some(true),
                security_group_ids: None,
            },
            "no group picked: not sent, Neutron applies the default group"
        );
        let full = (d.build)(&vals(&[
            ("name", "vrrp"),
            ("admin_up", "true"),
            ("mac", "fa:16:3e:00:11:22"),
            ("subnet", "s1"),
            ("vnic_type", "direct"),
            ("port_security", "false"),
        ]))
        .unwrap();
        let OsAction::PortCreate {
            mac_address,
            subnet_id,
            vnic_type,
            port_security,
            security_group_ids,
            ..
        } = full
        else {
            panic!("{full:?}")
        };
        assert_eq!(mac_address.as_deref(), Some("fa:16:3e:00:11:22"));
        assert_eq!(subnet_id.as_deref(), Some("s1"));
        assert_eq!(vnic_type.as_deref(), Some("direct"));
        assert_eq!(port_security, Some(false));
        assert_eq!(security_group_ids, None);
        let g = (d.build)(&vals(&[("port_security", "true"), ("groups", "g1,g2")])).unwrap();
        assert!(
            matches!(&g, OsAction::PortCreate { security_group_ids: Some(ids), .. } if ids == &["g1", "g2"]),
            "{g:?}"
        );
        assert!(
            !super::super::instances::port_groups_on(&[("port_security".to_string(), "false".to_string())].into()),
            "port security off closes the groups step"
        );
    }

    #[test]
    fn subnet_dialogs_follow_the_network_settings() {
        use crate::prefs::{AllowedCidrs, NetworkPrefs};
        let field = |fs: &[Field], n: &str| fs.iter().find(|f| f.name == n).cloned().unwrap();
        let def = subnet_fields(Lang::EnUs, None, &NetworkPrefs::default());
        assert_eq!(field(&def, "dns").default, "", "no DNS servers by default");
        assert!(matches!(field(&def, "ip_version").kind, Kind::Select(Source::Static(o)) if o.len() == 2));
        let net = NetworkPrefs {
            default_dns_nameservers: vec!["10.0.0.2".into(), "10.0.0.3".into()],
            enable_ipv6: false,
            allowed_private_subnet_cidr: AllowedCidrs {
                ipv4: vec!["10.0.0.0/8".into()],
                ipv6: vec![],
            },
            ..Default::default()
        };
        let fs = subnet_fields(Lang::EnUs, None, &net);
        assert_eq!(field(&fs, "dns").default, "10.0.0.2\n10.0.0.3");
        assert!(matches!(field(&fs, "ip_version").kind, Kind::Select(Source::Static(o)) if o.len() == 1));
        let check = subnet_check(Lang::EnUs, net);
        let vals = |pairs: &[(&str, &str)]| {
            pairs
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect::<Vals>()
        };
        let sets = Sets::default();
        assert!(check(&vals(&[("cidr", "10.1.0.0/24")]), &sets).is_empty());
        assert_eq!(check(&vals(&[("cidr", "172.16.0.0/24")]), &sets)[0].0, "cidr");
        assert!(
            check(&vals(&[("with_subnet", "false"), ("cidr", "172.16.0.0/24")]), &sets).is_empty(),
            "no subnet: no check"
        );
        let a = OsAction::Batch(vec![(
            "s".into(),
            OsAction::SubnetCreate {
                network_id: "n".into(),
                spec: SubnetSpec {
                    cidr: "10.0.0.0/24".into(),
                    ..sample_subnet()
                },
            },
        )]);
        assert_eq!(a.new_subnet_cidrs(), ["10.0.0.0/24"]);
    }

    fn sample_subnet() -> SubnetSpec {
        SubnetSpec {
            name: String::new(),
            cidr: String::new(),
            ip_version: 4,
            gateway_ip: None,
            enable_dhcp: true,
            dns_nameservers: vec![],
            allocation_pools: vec![],
            ipv6_ra_mode: None,
            ipv6_address_mode: None,
            host_routes: vec![],
        }
    }

    #[test]
    fn admin_edit_network_sends_shared_and_external_and_shows_the_provider() {
        let net = NetworkRow {
            id: "n1".into(),
            name: "ext".into(),
            subnets: vec![],
            shared: false,
            external: true,
            status: "ACTIVE".into(),
            admin_up: true,
            availability_zones: vec![],
            owned: false,
            dhcp_agents: None,
            provider: Some(ProviderNetwork {
                network_type: "vlan".into(),
                physical_network: Some("physnet1".into()),
                segmentation_id: Some(120),
            }),
        };
        let d = admin_edit_network_dialog(Lang::EnUs, &net);
        assert_eq!(
            d.fields.iter().map(|f| f.name).collect::<Vec<_>>(),
            ["name", "admin_up", "shared", "external"],
            "Horizon's four fields"
        );
        assert!(
            d.intro[0].contains("vlan") && d.intro[0].contains("physnet1") && d.intro[0].contains("120"),
            "{:?}",
            d.intro
        );
        let a = (d.build)(&vals(&[
            ("name", "ext"),
            ("admin_up", "true"),
            ("shared", "true"),
            ("external", "false"),
        ]))
        .unwrap();
        assert_eq!(
            a,
            OsAction::AdminNetworkUpdate {
                id: "n1".into(),
                name: "ext".into(),
                admin_up: true,
                shared: true,
                external: false
            }
        );
    }

    #[test]
    fn admin_network_form_builds_provider_and_owner() {
        let d = admin_create_network_dialog(Lang::EnUs);
        let base = [
            ("name", "ext"),
            ("project_id", "p1"),
            ("admin_up", "true"),
            ("shared", "true"),
            ("external", "true"),
            ("with_subnet", "false"),
        ];
        let with = |extra: &[(&'static str, &'static str)]| vals(&[&base[..], extra].concat());
        let a = (d.build)(&with(&[
            ("provider_type", "vlan"),
            ("physical_network", "physnet1"),
            ("segmentation_id", "120"),
        ]))
        .unwrap();
        let OsAction::AdminNetworkCreate(spec) = a else {
            panic!()
        };
        assert_eq!(
            (
                spec.project_id.as_str(),
                spec.shared,
                spec.external,
                spec.subnet.is_none()
            ),
            ("p1", true, true, true)
        );
        assert_eq!(
            spec.provider,
            Some(ProviderNetwork {
                network_type: "vlan".into(),
                physical_network: Some("physnet1".into()),
                segmentation_id: Some(120)
            })
        );
        assert!(
            (d.build)(&with(&[("provider_type", "vlan"), ("segmentation_id", "120")])).is_err(),
            "vlan without a physical network"
        );
        assert!(
            (d.build)(&with(&[("provider_type", "vxlan"), ("segmentation_id", "99999999")])).is_err(),
            "VNI out of range"
        );
        assert!(
            (d.build)(&vals(&[("provider_type", "vxlan")])).is_err(),
            "the project is required"
        );
        let a = (d.build)(&with(&[
            ("provider_type", "local"),
            ("mtu", "1450"),
            ("az_hints", "az1,az2"),
        ]))
        .unwrap();
        let OsAction::AdminNetworkCreate(spec) = a else {
            panic!()
        };
        assert_eq!(
            (spec.mtu, spec.az_hints.clone()),
            (Some(1450), vec!["az1".to_string(), "az2".to_string()])
        );
        assert_eq!(
            d.fields
                .iter()
                .find(|f| f.name == "provider_type")
                .map(|f| f.default.as_str()),
            Some("local"),
            "Horizon preselects Local"
        );
    }

    #[test]
    fn rbac_edit_changes_only_the_target_and_starts_from_the_current_one() {
        let r = RbacPolicyRow {
            id: "r1".into(),
            project: "admin".into(),
            object_type: "network".into(),
            object: Ref {
                id: "n1".into(),
                name: "public".into(),
            },
            target: "demo".into(),
            target_id: "p2".into(),
            action: "access_as_shared".into(),
        };
        let labels: Vec<String> = rbac_policy_items(Lang::EnUs, &r).into_iter().map(|m| m.label).collect();
        assert_eq!(
            labels,
            ["Edit Policy", "Delete RBAC Policy"],
            "Horizon's row menu, delete last"
        );
        let d = edit_rbac_policy_dialog(Lang::EnUs, &r);
        assert_eq!(
            (d.fields.len(), d.fields[0].default.as_str()),
            (1, "p2"),
            "one field, preselected with the target's ID"
        );
        let a = (d.build)(&vals(&[("target_project", "*")])).unwrap();
        assert_eq!(
            a,
            OsAction::RbacPolicyUpdate {
                id: "r1".into(),
                target_project: "*".into()
            }
        );
    }

    #[test]
    fn rbac_form_picks_the_object_by_kind() {
        let d = create_rbac_policy_dialog(Lang::EnUs);
        let a = (d.build)(&vals(&[
            ("target_project", "*"),
            ("kind", "external_network"),
            ("network_id", "n1"),
            ("qos_policy_id", "q1"),
        ]))
        .unwrap();
        assert_eq!(
            a,
            OsAction::RbacPolicyCreate {
                kind: "external_network".into(),
                object_id: "n1".into(),
                target_project: "*".into()
            }
        );
        let a = (d.build)(&vals(&[
            ("target_project", "p2"),
            ("kind", "shared_qos_policy"),
            ("qos_policy_id", "q1"),
        ]))
        .unwrap();
        assert_eq!(
            a,
            OsAction::RbacPolicyCreate {
                kind: "shared_qos_policy".into(),
                object_id: "q1".into(),
                target_project: "p2".into()
            }
        );
        assert!(
            (d.build)(&vals(&[("target_project", "p2"), ("kind", "shared_network")])).is_err(),
            "the network is required"
        );
    }

    #[test]
    fn subnet_steps_read_ipv6_modes_and_host_routes() {
        let d = create_network_dialog(Lang::EnUs);
        let base = [("with_subnet", "true"), ("dhcp", "true")];
        let build = |extra: &[(&'static str, &'static str)]| (d.build)(&vals(&[&base[..], extra].concat()));
        let subnet = |a: OsAction| match a {
            OsAction::NetworkCreate { subnet: Some(s), .. } => s,
            other => panic!("{other:?}"),
        };
        let s = subnet(
            build(&[
                ("cidr", "2001:db8::/64"),
                ("ip_version", "6"),
                ("ipv6_modes", "none/slaac"),
                ("host_routes", "2001:db8:1::/64,2001:db8::1"),
            ])
            .unwrap(),
        );
        assert_eq!((s.ipv6_ra_mode, s.ipv6_address_mode.as_deref()), (None, Some("slaac")));
        assert_eq!(
            s.host_routes,
            vec![("2001:db8:1::/64".to_string(), "2001:db8::1".to_string())]
        );
        let s = subnet(
            build(&[
                ("cidr", "10.0.0.0/24"),
                ("ip_version", "4"),
                ("ipv6_modes", "slaac/slaac"),
            ])
            .unwrap(),
        );
        assert_eq!(s.ipv6_address_mode, None, "IPv4 ignores a leftover IPv6 mode");
        assert!(
            build(&[
                ("cidr", "10.0.0.0/24"),
                ("ip_version", "4"),
                ("host_routes", "10.1.0.0/24")
            ])
            .is_err(),
            "a route needs its next hop"
        );
    }

    #[test]
    fn network_form_with_and_without_subnet() {
        let d = create_network_dialog(Lang::EnUs);
        let a = (d.build)(&vals(&[("name", "n"), ("admin_up", "true"), ("with_subnet", "false")])).unwrap();
        assert!(matches!(
            a,
            OsAction::NetworkCreate {
                subnet: None,
                mtu: None,
                ..
            }
        ));
        let a = (d.build)(&vals(&[("name", "n"), ("mtu", "1400")])).unwrap();
        assert!(matches!(a, OsAction::NetworkCreate { mtu: Some(1400), .. }));
        let a = (d.build)(&vals(&[
            ("with_subnet", "true"),
            ("cidr", "10.0.0.0/24"),
            ("ip_version", "4"),
            ("no_gateway", "true"),
            ("dhcp", "true"),
            ("pools", "10.0.0.10,10.0.0.20"),
            ("dns", "1.1.1.1\n8.8.8.8"),
        ]))
        .unwrap();
        let OsAction::NetworkCreate { subnet: Some(s), .. } = a else {
            panic!()
        };
        assert_eq!(s.gateway_ip.as_deref(), Some(""));
        assert_eq!(s.allocation_pools, vec![("10.0.0.10".into(), "10.0.0.20".into())]);
        assert_eq!(s.dns_nameservers.len(), 2);
        assert!((d.build)(&vals(&[("with_subnet", "true"), ("cidr", "x"), ("pools", "nocomma")])).is_err());
    }

    #[test]
    fn disable_gateway_hides_the_gateway_ip_and_ignores_a_stale_value() {
        let fields = subnet_fields(Lang::EnUs, None, &Default::default());
        let gw = fields.iter().find(|f| f.name == "gateway").unwrap();
        let show = gw.show_if.unwrap();
        assert!(show(&vals(&[("no_gateway", "false")]).0));
        assert!(!show(&vals(&[("no_gateway", "true")]).0));
        let v = vals(&[("cidr", "10.0.0.0/24"), ("gateway", "10.0.0.1"), ("no_gateway", "true")]);
        assert_eq!(subnet_spec(&v, Lang::EnUs).unwrap().gateway_ip.as_deref(), Some(""));
    }

    #[test]
    fn foreign_networks_and_the_default_group_are_read_only() {
        let net = |owned| NetworkRow {
            id: "n".into(),
            name: "public".into(),
            subnets: vec![],
            shared: false,
            external: true,
            status: "ACTIVE".into(),
            admin_up: true,
            availability_zones: vec![],
            owned,
            dhcp_agents: None,
            provider: None,
        };
        assert!(network_items(Lang::EnUs, &net(false)).is_empty());
        let labels = |items: Vec<MenuItem>| items.into_iter().map(|m| m.label).collect::<Vec<_>>();
        assert_eq!(
            labels(network_items(Lang::EnUs, &net(true))),
            ["Edit Network", "Create Subnet", "Create Port", "Delete Network"]
        );
        assert_eq!(
            labels(admin_network_items(Lang::EnUs, &net(false))),
            ["Edit Network", "Create Subnet", "Delete Network"],
            "Admin: any project's network, Horizon's admin menu"
        );
        assert_eq!(
            labels(security_group_items(Lang::EnUs, "g", "default", None, true)),
            ["Manage Rules"]
        );
        assert!(security_group_items(Lang::EnUs, "g", "default", None, false).is_empty());
        assert_eq!(security_group_items(Lang::EnUs, "g", "web", None, true).len(), 3);
    }
}
