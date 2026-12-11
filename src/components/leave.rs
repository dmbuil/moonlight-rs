//! Leaving a detail page once its own resource is deleted: the page would only
//! refetch into *This resource does not exist*, so the dialog goes back to the list.

use crate::model::OsAction;

/// A detail page that a delete makes obsolete.
#[derive(Clone, Debug, PartialEq)]
pub struct Removal {
    /// The URL path of the detail page of the resource the action removes.
    page: String,
    /// The list that page belongs to (`app.rs` routes).
    pub list: &'static str,
    /// The detail route without its ID, when the action creates the resource's replacement
    /// ([`OsAction::AlarmRecreate`]): the dialog then goes to the new one's page.
    replaced_at: Option<&'static str>,
}

impl Removal {
    /// What `action` removes, when that resource has a detail page.
    pub fn of(action: &OsAction) -> Option<Self> {
        use OsAction as A;
        // (the detail route without its `:id`, the ID or name in it)
        let (route, id) = match action {
            A::ServerDelete { id } => ("/project/instances", id),
            A::ImageDelete { id } => ("/project/images", id),
            A::KeyPairDelete { name } => ("/project/key_pairs", name),
            A::ServerGroupDelete { id } => ("/project/server_groups", id),
            A::VolumeDelete { id } => ("/project/volumes", id),
            A::SnapshotDelete { id } => ("/project/snapshots", id),
            A::BackupDelete { id } => ("/project/backups", id),
            A::VolumeGroupDelete { id, .. } => ("/project/volume_groups", id),
            A::GroupSnapshotDelete { id } => ("/project/vg_snapshots", id),
            A::NetworkDelete { id } => ("/project/networks", id),
            A::SubnetDelete { id } => ("/project/networks/subnets", id),
            A::PortDelete { id } => ("/project/networks/ports", id),
            A::RouterDelete { id } => ("/project/routers", id),
            A::SecurityGroupDelete { id } => ("/project/security_groups", id),
            A::FloatingIpRelease { id } => ("/project/floating_ips", id),
            A::TrunkDelete { id } => ("/project/trunks", id),
            A::FirewallGroupDelete { id } => ("/project/firewall/groups", id),
            A::FirewallPolicyDelete { id } => ("/project/firewall/policies", id),
            A::FirewallRuleDelete { id } => ("/project/firewall/rules", id),
            A::QosPolicyDelete { id } => ("/project/qos", id),
            A::LoadBalancerDelete { id, .. } => ("/project/load_balancers", id),
            A::SecretDelete { id } => ("/project/key_manager/secrets", id),
            A::ContainerDelete { id } => ("/project/key_manager/containers", id),
            A::OrderDelete { id } => ("/project/key_manager/orders", id),
            A::StackDelete { id, .. } => ("/project/stacks", id),
            A::AlarmDelete { id } | A::AlarmRecreate { id, .. } => ("/project/alarms", id),
            A::MetadefNamespaceDelete { id } => ("/admin/metadata_defs", id),
            A::ProjectDelete { id } => ("/identity/projects", id),
            A::UserDelete { id } => ("/identity/users", id),
            A::GroupDelete { id } => ("/identity/groups", id),
            A::AppCredentialDelete { id, .. } => ("/identity/application_credentials", id),
            _ => return None,
        };
        // Two routes have no list of their own: subnets and ports sit under
        // Networks, and Firewall Groups is the Firewall panel's first page.
        let list = match route {
            "/project/networks/subnets" | "/project/networks/ports" => "/project/networks",
            "/project/firewall/groups" => "/project/firewall",
            other => other,
        };
        let replaced_at = matches!(action, A::AlarmRecreate { .. }).then_some(route);
        Some(Removal {
            page: format!("{route}/{id}"),
            list,
            replaced_at,
        })
    }

    /// Where to go once the resource is gone: its replacement's page when the action
    /// created one (`created`, its ID), else the list.
    pub fn next(&self, created: Option<&str>) -> String {
        match (self.replaced_at, created) {
            (Some(route), Some(id)) => format!("{route}/{id}"),
            _ => self.list.to_string(),
        }
    }

    /// Whether `path` (the current URL, percent-decoded) is the removed
    /// resource's own page. Deleting a child's row, a subnet on its network's
    /// page, is not.
    pub fn leaves(&self, path: &str) -> bool {
        self.page == path
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secret(id: &str) -> Removal {
        Removal::of(&OsAction::SecretDelete { id: id.into() }).unwrap()
    }

    #[test]
    fn only_the_removed_resources_own_page_is_left() {
        let r = secret("s1");
        assert_eq!(r.list, "/project/key_manager/secrets");
        assert!(r.leaves("/project/key_manager/secrets/s1"));
        assert!(!r.leaves("/project/key_manager/secrets"));
        assert!(!r.leaves("/project/key_manager/secrets/s2"));
        assert!(!r.leaves("/project/key_manager/containers/s1"));

        // A subnet deleted from its network's page.
        let r = Removal::of(&OsAction::SubnetDelete { id: "sub".into() }).unwrap();
        assert!(!r.leaves("/project/networks/net"));

        // A key pair named like its panel, deleted from the list.
        let r = Removal::of(&OsAction::KeyPairDelete {
            name: "key_pairs".into(),
        })
        .unwrap();
        assert!(!r.leaves("/project/key_pairs"));
        assert!(r.leaves("/project/key_pairs/key_pairs"));
    }

    #[test]
    fn a_recreated_alarm_leads_to_its_replacement() {
        let r = Removal::of(&OsAction::AlarmRecreate {
            id: "old".into(),
            spec: Default::default(),
        })
        .unwrap();
        assert!(r.leaves("/project/alarms/old"));
        assert_eq!(r.next(Some("new")), "/project/alarms/new");
        assert_eq!(r.next(None), "/project/alarms", "no ID came back: the list");
        let deleted = Removal::of(&OsAction::AlarmDelete { id: "old".into() }).unwrap();
        assert_eq!(
            deleted.next(Some("new")),
            "/project/alarms",
            "a delete replaces nothing"
        );
    }

    #[test]
    fn routes_without_a_list_of_their_own() {
        let list = |a| Removal::of(&a).unwrap().list;
        assert_eq!(list(OsAction::SubnetDelete { id: "x".into() }), "/project/networks");
        assert_eq!(list(OsAction::PortDelete { id: "x".into() }), "/project/networks");
        assert_eq!(
            list(OsAction::FirewallGroupDelete { id: "x".into() }),
            "/project/firewall"
        );
        assert_eq!(
            list(OsAction::FirewallRuleDelete { id: "x".into() }),
            "/project/firewall/rules"
        );
    }

    /// Every route in the table is one `app.rs` serves.
    #[test]
    fn the_pages_are_routes() {
        let routes = include_str!("../app.rs");
        let id = || "x".to_string();
        let actions = [
            OsAction::ServerDelete { id: id() },
            OsAction::ImageDelete { id: id() },
            OsAction::KeyPairDelete { name: id() },
            OsAction::ServerGroupDelete { id: id() },
            OsAction::VolumeDelete { id: id() },
            OsAction::SnapshotDelete { id: id() },
            OsAction::BackupDelete { id: id() },
            OsAction::VolumeGroupDelete {
                id: id(),
                delete_volumes: false,
            },
            OsAction::GroupSnapshotDelete { id: id() },
            OsAction::NetworkDelete { id: id() },
            OsAction::SubnetDelete { id: id() },
            OsAction::PortDelete { id: id() },
            OsAction::RouterDelete { id: id() },
            OsAction::SecurityGroupDelete { id: id() },
            OsAction::FloatingIpRelease { id: id() },
            OsAction::TrunkDelete { id: id() },
            OsAction::FirewallGroupDelete { id: id() },
            OsAction::FirewallPolicyDelete { id: id() },
            OsAction::FirewallRuleDelete { id: id() },
            OsAction::QosPolicyDelete { id: id() },
            OsAction::LoadBalancerDelete {
                id: id(),
                cascade: true,
            },
            OsAction::SecretDelete { id: id() },
            OsAction::ContainerDelete { id: id() },
            OsAction::OrderDelete { id: id() },
            OsAction::StackDelete { name: id(), id: id() },
            OsAction::AlarmDelete { id: id() },
            OsAction::MetadefNamespaceDelete { id: id() },
            OsAction::ProjectDelete { id: id() },
            OsAction::UserDelete { id: id() },
            OsAction::GroupDelete { id: id() },
            OsAction::AppCredentialDelete {
                user_id: id(),
                id: id(),
            },
        ];
        for a in actions {
            let r = Removal::of(&a).unwrap();
            let route = r.page.strip_suffix("/x").unwrap();
            let (dashboard, rest) = route[1..].split_once('/').unwrap();
            assert!(routes.contains(&format!("path!(\"/{dashboard}\")")), "{route}");
            let param = if matches!(a, OsAction::KeyPairDelete { .. }) {
                ":name"
            } else {
                ":id"
            };
            assert!(routes.contains(&format!("path!(\"{rest}/{param}\")")), "{route}");
        }
        assert_eq!(Removal::of(&OsAction::RuleDelete { id: id() }), None);
    }
}
