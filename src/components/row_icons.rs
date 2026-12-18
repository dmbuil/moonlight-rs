//! Which actions of a table row show as icon buttons, and with what icon (`RowActions`).
//! Pure: it reads only the menu entries.

use super::dialog::MenuItem;
use super::mistica_icons::*;
use crate::i18n::{K, Lang, t};

/// A Mística icon's paths.
type Icon = &'static [&'static str];

/// Each action's icon, found by the entry's label: the menus are built in some thirty places
/// and the label is what they all share. An entry missing here still works (see [`icon`]).
const ICONS: &[(Icon, &[K])] = &[
    (
        EDIT_PENCIL,
        &[
            K::Edit,
            K::EditAggregate,
            K::EditAlarm,
            K::EditBackup,
            K::EditConsumer,
            K::EditFirewallGroup,
            K::EditFlavor,
            K::EditGroup,
            K::EditGroupType,
            K::EditHealthMonitor,
            K::EditImage,
            K::EditInstance,
            K::EditL7Policy,
            K::EditL7Rule,
            K::EditListener,
            K::EditLoadBalancer,
            K::EditMember,
            K::EditNamespace,
            K::EditNetwork,
            K::EditPolicy,
            K::EditPool,
            K::EditPort,
            K::EditProject,
            K::EditRouter,
            K::EditRule,
            K::EditSecurityGroup,
            K::EditSnapshot,
            K::EditSubnet,
            K::EditTrunk,
            K::EditVolume,
            K::EditVolumeType,
        ],
    ),
    (PHOTO_CAMERA, &[K::CreateSnapshot]),
    (PLAY, &[K::StartInstance, K::EnableService]),
    (POWER, &[K::DisableService]),
    (CHECK, &[K::ConfirmResize, K::SetActiveProject, K::SetDomainContext]),
    (ROCKET, &[K::LaunchAsInstance, K::LaunchFromRow]),
    (LINK, &[K::Associate, K::AssociateFloatingIp, K::SetGateway]),
    (UNLINK, &[K::Disassociate, K::ClearGateway]),
    (ADD_MORE, &[K::AddRule, K::InsertRule, K::AddSubport, K::CreateGroup]),
    (
        REFRESH,
        &[
            K::UpdateVolumeStatus,
            K::UpdateSnapshotStatus,
            K::RestoreBackup,
            K::ChangeStackTemplate,
            K::EvacuateHost,
            K::MigrateHost,
            K::DrainHost,
        ],
    ),
    (GROUP, &[K::ManageMembers]),
    (LOCK_CLOSED, &[K::EditAccess]),
    (
        SETTINGS,
        &[
            K::ManageRules,
            K::ManageQosAssociation,
            K::ManageVolumes,
            K::SetAlarmState,
        ],
    ),
];

/// The icon listed for `label`, if any.
fn listed(label: &str, lang: Lang) -> Option<Icon> {
    ICONS
        .iter()
        .find(|(_, keys)| keys.iter().any(|k| t(lang, *k) == label))
        .map(|(icon, _)| *icon)
}

/// `item`'s icon; a bin for an unlisted destructive entry, a cog for any other.
pub fn icon(item: &MenuItem, lang: Lang) -> Icon {
    listed(&item.label, lang).unwrap_or(if item.danger { TRASH_CAN } else { SETTINGS })
}

/// The entries that show as icons beside the *More* menu: the first one (the row's main action)
/// and the row's *Edit*, when that is another one.
pub fn quick(items: &[MenuItem], lang: Lang) -> Vec<usize> {
    if items.is_empty() {
        return Vec::new();
    }
    let edits = |it: &MenuItem| listed(&it.label, lang) == Some(EDIT_PENCIL);
    let mut out = vec![0];
    if !edits(&items[0]) {
        out.extend(items.iter().position(edits));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::ops::{Op, allowed};

    fn items(keys: &[K]) -> Vec<MenuItem> {
        keys.iter().map(|k| MenuItem::link(t(Lang::EnUs, *k), "/x")).collect()
    }

    #[test]
    fn main_action_and_edit_show_as_icons() {
        let l = Lang::EnUs;
        assert_eq!(
            quick(&items(&[K::CreateSnapshot, K::AssociateFloatingIp, K::EditInstance]), l),
            [0, 2]
        );
        assert_eq!(
            quick(&items(&[K::EditNetwork, K::CreateSubnet]), l),
            [0],
            "Edit is the main one"
        );
        assert_eq!(quick(&items(&[K::DeleteSnapshot]), l), [0]);
        assert!(quick(&[], l).is_empty());
    }

    #[test]
    fn every_main_instance_action_has_its_own_icon() {
        let label = |op| match op {
            Op::Start => K::StartInstance,
            Op::Snapshot => K::CreateSnapshot,
            Op::ConfirmResize => K::ConfirmResize,
            Op::Edit => K::EditInstance,
            other => panic!("{other:?} can now come first: give it an icon"),
        };
        for status in [
            "ACTIVE",
            "SHUTOFF",
            "PAUSED",
            "SUSPENDED",
            "ERROR",
            "RESCUE",
            "SHELVED",
            "VERIFY_RESIZE",
            "BUILD",
        ] {
            for busy in [false, true] {
                let first = allowed(status, Some(false), busy)[0];
                for lang in [Lang::EnUs, Lang::EsEs] {
                    assert!(
                        listed(t(lang, label(first)), lang).is_some(),
                        "{status} busy={busy} {first:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_label_has_one_icon_in_each_language() {
        for lang in [Lang::EnUs, Lang::EsEs] {
            for (icon, keys) in ICONS {
                for k in *keys {
                    assert_eq!(listed(t(lang, *k), lang), Some(*icon), "{} ({lang:?})", t(lang, *k));
                }
            }
        }
    }
}
