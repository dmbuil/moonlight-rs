//! Security groups and their rules.

use super::*;

/// *Create Security Group*: name and description.
pub fn create_security_group_dialog(lang: Lang) -> Dialog {
    Dialog::form(
        t(lang, K::CreateSecurityGroup),
        t(lang, K::CreateSecurityGroup),
        vec![
            Field::text("name", t(lang, K::Name)).required(),
            Field::area("description", t(lang, K::Description)),
        ],
        move |v| {
            Ok(OsAction::SecurityGroupCreate {
                name: req(v, "name", K::Name, lang)?,
                description: v.opt("description"),
            })
        },
    )
    .intro(t(lang, K::SecurityGroupIntro))
}

/// `default` only gets *Manage Rules*: Neutron won't delete it, and renaming it
/// is pointless (Horizon offers neither).
pub fn security_group_items(
    lang: Lang,
    id: &str,
    name: &str,
    description: Option<&str>,
    with_manage: bool,
) -> Vec<MenuItem> {
    let mut items = Vec::new();
    if with_manage {
        items.push(MenuItem::link(
            t(lang, K::ManageRules),
            format!("/project/security_groups/{id}"),
        ));
    }
    if name == "default" {
        return items;
    }
    let (i, n, d) = (id.to_string(), name.to_string(), description.unwrap_or("").to_string());
    items.push(MenuItem::dialog(t(lang, K::EditSecurityGroup), move || {
        let i = i.clone();
        Dialog::form(
            t(lang, K::EditSecurityGroup),
            t(lang, K::Save),
            vec![
                Field::text("name", t(lang, K::Name)).value(n.clone()).required(),
                Field::area("description", t(lang, K::Description)).value(d.clone()),
            ],
            move |v| {
                Ok(OsAction::SecurityGroupUpdate {
                    id: i.clone(),
                    name: req(v, "name", K::Name, lang)?,
                    description: v.opt("description"),
                })
            },
        )
    }));
    let (i, n) = (id.to_string(), name.to_string());
    items.push(MenuItem::danger(t(lang, K::DeleteSecurityGroup), move || {
        Dialog::confirm(
            lang,
            t(lang, K::DeleteSecurityGroup),
            n.clone(),
            OsAction::SecurityGroupDelete { id: i.clone() },
        )
    }));
    items
}

/// A rule template of *Add Rule*: a protocol and its ports, filled in for the user.
struct Template {
    /// The *Rule* select's value.
    value: &'static str,
    /// Protocol names are the same in every language; the *All …* ones are translated.
    label: Result<&'static str, K>,
    protocol: &'static str,
    /// `None` = no ports sent (ICMP: every type and code).
    ports: Option<(i32, i32)>,
}

/// One service on one TCP port.
const fn tcp(value: &'static str, label: &'static str, port: i32) -> Template {
    Template {
        value,
        label: Ok(label),
        protocol: "tcp",
        ports: Some((port, port)),
    }
}

/// Horizon's default `SECURITY_GROUP_RULES`, in its order.
const TEMPLATES: [Template; 18] = [
    Template {
        value: "all_icmp",
        label: Err(K::RuleAllIcmp),
        protocol: "icmp",
        ports: None,
    },
    Template {
        value: "all_tcp",
        label: Err(K::RuleAllTcp),
        protocol: "tcp",
        ports: Some((1, 65535)),
    },
    Template {
        value: "all_udp",
        label: Err(K::RuleAllUdp),
        protocol: "udp",
        ports: Some((1, 65535)),
    },
    tcp("dns", "DNS", 53),
    tcp("http", "HTTP", 80),
    tcp("https", "HTTPS", 443),
    tcp("imap", "IMAP", 143),
    tcp("imaps", "IMAPS", 993),
    tcp("ldap", "LDAP", 389),
    tcp("ms_sql", "MS SQL", 1433),
    tcp("mysql", "MYSQL", 3306),
    tcp("pop3", "POP3", 110),
    tcp("pop3s", "POP3S", 995),
    tcp("rdp", "RDP", 3389),
    tcp("smtp", "SMTP", 25),
    tcp("smtps", "SMTPS", 465),
    tcp("ssh", "SSH", 22),
    Template {
        value: "custom",
        label: Err(K::RuleCustom),
        protocol: "",
        ports: None,
    },
];

/// The protocol names Neutron accepts in place of a number.
const PROTOCOL_NAMES: [&str; 25] = [
    "ah",
    "dccp",
    "egp",
    "esp",
    "gre",
    "hopopt",
    "icmp",
    "icmpv6",
    "igmp",
    "ip",
    "ipip",
    "ipv6-encap",
    "ipv6-frag",
    "ipv6-icmp",
    "ipv6-nonxt",
    "ipv6-opts",
    "ipv6-route",
    "ospf",
    "pgm",
    "rsvp",
    "sctp",
    "tcp",
    "udp",
    "udplite",
    "vrrp",
];

/// *Other Protocol*: an IP protocol number (0-255) or a name Neutron knows, lower-cased.
fn other_protocol(raw: &str) -> Option<String> {
    let p = raw.trim().to_ascii_lowercase();
    let number = !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()) && p.parse::<u8>().is_ok();
    (number || PROTOCOL_NAMES.contains(&p.as_str())).then_some(p)
}

/// Whether Neutron takes a port range (or ICMP type and code) with `protocol`.
fn has_ports(protocol: &str) -> bool {
    matches!(
        protocol,
        "tcp"
            | "udp"
            | "sctp"
            | "dccp"
            | "udplite"
            | "icmp"
            | "icmpv6"
            | "ipv6-icmp"
            | "1"
            | "6"
            | "17"
            | "33"
            | "58"
            | "132"
            | "136"
    )
}

/// *Add Rule* to a security group: a rule template or Neutron's rule fields, each with a help
/// text under it instead of Horizon's side panel. With *Custom*, the ports stay visible
/// whatever the protocol; their help says when they don't apply.
pub fn add_rule_dialog(lang: Lang, group_id: &str) -> Dialog {
    let tr = |k| t(lang, k).to_string();
    let g = group_id.to_string();
    Dialog::form(
        tr(K::AddRule),
        tr(K::AddRule),
        vec![
            Field::select("rule", tr(K::Rule), rule_options(lang))
                .value("custom")
                .required()
                .help(tr(K::RuleTemplateHelp)),
            Field::select(
                "direction",
                tr(K::Direction),
                options(&[("ingress", K::Ingress), ("egress", K::Egress)], lang),
            )
            .value("ingress")
            .required()
            .help(tr(K::DirectionHelp)),
            Field::select("ethertype", tr(K::EtherType), options_raw(&["IPv4", "IPv6"]))
                .value("IPv4")
                .required()
                .help(tr(K::EtherTypeHelp)),
            Field::select(
                "protocol",
                tr(K::IpProtocol),
                Source::Static(vec![
                    ("tcp".into(), "tcp".into()),
                    ("udp".into(), "udp".into()),
                    ("icmp".into(), "icmp".into()),
                    ("other".into(), tr(K::OtherProtocol)),
                ]),
            )
            .help(tr(K::IpProtocolHelp))
            .when("rule", "custom"),
            Field::text("protocol_number", tr(K::ProtocolNumber))
                .required()
                .help(tr(K::ProtocolNumberHelp))
                .when("protocol", "other"),
            Field::number("port_min", tr(K::PortFrom), 0)
                .help(tr(K::PortFromHelp))
                .tip(tr(K::TipPortFrom))
                .when("rule", "custom"),
            Field::number("port_max", tr(K::PortTo), 0)
                .help(tr(K::PortToHelp))
                .when("rule", "custom"),
            Field::text("cidr", tr(K::RemoteCidr))
                .value("0.0.0.0/0")
                .help(tr(K::RemoteCidrHelp)),
            Field::select(
                "remote_group",
                tr(K::RemoteGroup),
                Source::Set(ChoiceSet::SecurityGroupIds),
            )
            .help(tr(K::RemoteGroupHelp))
            .tip(tr(K::TipRemoteGroup)),
            Field::text("description", tr(K::Description)).help(tr(K::RuleDescriptionHelp)),
        ],
        move |v| {
            let to_i32 = |k: &str, label: K| -> Result<Option<i32>, String> {
                v.num(k)
                    .map(|o| o.map(|n| n as i32))
                    .map_err(|_| t(lang, label).to_string())
            };
            let (protocol, port_min, port_max) = match TEMPLATES
                .iter()
                .find(|x| x.value == v.get("rule") && x.value != "custom")
            {
                Some(x) => (Some(x.protocol.to_string()), x.ports.map(|p| p.0), x.ports.map(|p| p.1)),
                None => {
                    let protocol = match v.get("protocol").as_str() {
                        "other" => Some(
                            other_protocol(&v.get("protocol_number"))
                                .ok_or_else(|| t(lang, K::ProtocolUnknown).to_string())?,
                        ),
                        _ => v.opt("protocol"),
                    };
                    (
                        protocol,
                        to_i32("port_min", K::PortFrom)?,
                        to_i32("port_max", K::PortTo)?,
                    )
                }
            };
            Ok(OsAction::RuleCreate(RuleSpec {
                security_group_id: g.clone(),
                direction: req(v, "direction", K::Direction, lang)?,
                ethertype: req(v, "ethertype", K::EtherType, lang)?,
                protocol,
                port_min,
                port_max,
                // A remote group wins over the default CIDR.
                remote_ip_prefix: if v.opt("remote_group").is_some() {
                    None
                } else {
                    v.opt("cidr")
                },
                remote_group_id: v.opt("remote_group"),
                description: v.opt("description"),
            }))
        },
    )
    // *Other Protocol*: a name or number Neutron knows, and no ports where it takes none.
    .check(move |v, _| {
        let mut out = Vec::new();
        if v.get("protocol").map(String::as_str) != Some("other") {
            return out;
        }
        let raw = v.get("protocol_number").map(String::as_str).unwrap_or_default();
        match other_protocol(raw) {
            None if !raw.trim().is_empty() => out.push(("protocol_number", t(lang, K::ProtocolUnknown).to_string())),
            Some(p) if !has_ports(&p) => {
                for port in ["port_min", "port_max"] {
                    if v.get(port).is_some_and(|x| !x.trim().is_empty()) {
                        out.push((port, t(lang, K::ProtocolWithoutPorts).to_string()));
                    }
                }
            }
            _ => {}
        }
        out
    })
    .intro(tr(K::AddRuleIntro))
}

/// The *Rule* choices: *Custom* first (the default), then Horizon's templates.
fn rule_options(lang: Lang) -> Source {
    let option = |x: &Template| {
        let label = match x.label {
            Ok(name) => name.to_string(),
            Err(k) => t(lang, k).to_string(),
        };
        (x.value.to_string(), label)
    };
    let (custom, templates): (Vec<_>, Vec<_>) = TEMPLATES.iter().partition(|x| x.value == "custom");
    Source::Static(custom.into_iter().chain(templates).map(option).collect())
}

/// A security group rule's menu (*Delete Rule*).
pub fn rule_items(lang: Lang, r: &RuleRow) -> Vec<MenuItem> {
    let (i, label) = (
        r.id.clone(),
        format!("{} {} {} {}", r.direction, r.ethertype, r.protocol, r.port_range),
    );
    vec![MenuItem::danger(t(lang, K::DeleteRule), move || {
        Dialog::confirm(
            lang,
            t(lang, K::DeleteRule),
            label.clone(),
            OsAction::RuleDelete { id: i.clone() },
        )
    })]
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    #[test]
    fn rule_form_prefers_remote_group_over_cidr() {
        let d = add_rule_dialog(Lang::EnUs, "sg");
        let a = (d.build)(&vals(&[
            ("direction", "ingress"),
            ("ethertype", "IPv4"),
            ("protocol", "tcp"),
            ("port_min", "22"),
            ("cidr", "0.0.0.0/0"),
        ]))
        .unwrap();
        let OsAction::RuleCreate(r) = a else { panic!() };
        assert_eq!(
            (r.port_min, r.remote_ip_prefix.as_deref()),
            (Some(22), Some("0.0.0.0/0"))
        );
        let a = (d.build)(&vals(&[
            ("direction", "egress"),
            ("ethertype", "IPv6"),
            ("remote_group", "other"),
            ("cidr", "0.0.0.0/0"),
        ]))
        .unwrap();
        let OsAction::RuleCreate(r) = a else { panic!() };
        assert_eq!(r.remote_ip_prefix, None);
        assert_eq!(r.remote_group_id.as_deref(), Some("other"));
    }

    #[test]
    fn rule_templates_fill_the_protocol_and_ports() {
        let d = add_rule_dialog(Lang::EnUs, "sg");
        let build = |values: &[(&str, &str)]| {
            let mut all = vec![("direction", "ingress"), ("ethertype", "IPv4")];
            all.extend_from_slice(values);
            match (d.build)(&vals(&all)) {
                Ok(OsAction::RuleCreate(r)) => Ok((r.protocol, r.port_min, r.port_max)),
                Ok(other) => panic!("{other:?}"),
                Err(e) => Err(e),
            }
        };
        let rule = |p: &str, min, max| Ok((Some(p.to_string()), min, max));
        assert_eq!(build(&[("rule", "ssh")]), rule("tcp", Some(22), Some(22)));
        assert_eq!(build(&[("rule", "all_udp")]), rule("udp", Some(1), Some(65535)));
        assert_eq!(build(&[("rule", "all_icmp")]), rule("icmp", None, None));
        let other = |p| build(&[("rule", "custom"), ("protocol", "other"), ("protocol_number", p)]);
        assert_eq!(other("112"), rule("112", None, None));
        assert_eq!(other(" VRRP "), rule("vrrp", None, None));
        for bad in ["", "256", "-1", "+6", "ipsec"] {
            assert!(other(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn ports_are_refused_for_a_protocol_without_them() {
        let d = add_rule_dialog(Lang::EnUs, "sg");
        let check = d.check.unwrap();
        let problems = |p: &str| {
            let v = [("protocol", "other"), ("protocol_number", p), ("port_min", "22")]
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect();
            check(&v, &Default::default())
                .into_iter()
                .map(|(field, _)| field)
                .collect::<Vec<_>>()
        };
        assert_eq!(problems("esp"), ["port_min"]);
        assert_eq!(problems("sctp"), Vec::<&str>::new());
        assert_eq!(problems("nope"), ["protocol_number"]);
    }

    #[test]
    fn every_rule_field_has_help_and_the_to_port_label_has_no_hint() {
        let d = add_rule_dialog(Lang::EnUs, "sg");
        let missing: Vec<_> = d.fields.iter().filter(|f| f.help.is_none()).map(|f| f.name).collect();
        assert!(missing.is_empty(), "fields without help: {missing:?}");
        let to = d.fields.iter().find(|f| f.name == "port_max").unwrap();
        assert_eq!(to.label, "To Port", "the \"empty = same\" hint moved to the help text");
    }
}
