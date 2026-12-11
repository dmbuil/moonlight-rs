//! What each resource can do: Horizon's create buttons and row-action menus,
//! expressed as dialogs that build an [`OsAction`]. Shared by list and detail pages.

//! What each resource can do: Horizon's create buttons and row-action menus,
//! expressed as dialogs that build an [`OsAction`]. Shared by list and detail pages.

use crate::components::dialog::{
    Dialog, DialogSize, Field, MenuItem, Sets, Source, Step, Vals, Values, caps, options, options_raw,
};
use crate::components::upload::{Picked, guess_format};
use crate::i18n::{K, Lang, t};
use crate::model::*;
use crate::prefs::ImageUpload;
use std::sync::Arc;

mod admin_compute;
mod admin_storage;
mod alarms;
mod firewall;
mod floating_ips;
mod identity;
mod images;
mod instances;
mod key_manager;
mod networks;
mod octavia;
mod octavia_parts;
mod qos;
mod quotas;
mod routers;
mod security_groups;
mod stacks;
#[cfg(test)]
pub(crate) mod testing;
mod trunks;
mod volumes;

pub use admin_compute::*;
pub use admin_storage::*;
pub use alarms::*;
pub use firewall::*;
pub use floating_ips::*;
pub use identity::*;
pub use images::*;
pub use instances::*;
pub use key_manager::*;
pub use networks::*;
pub use octavia::*;
pub use octavia_parts::*;
pub use qos::*;
pub use quotas::*;
pub use routers::*;
pub use security_groups::*;
pub use stacks::*;
pub use trunks::*;
pub use volumes::*;

/// Field `k`, or `"<label>: <required field>"` when it is empty: a value the request cannot do
/// without even when the form's own `required` check does not cover it.
fn req(v: &Values, k: &str, label: K, lang: Lang) -> Result<String, String> {
    v.opt(k)
        .ok_or_else(|| format!("{}: {}", t(lang, label), t(lang, K::RequiredField)))
}

/// Field `k` as a `T` (`u16`, `u32`, `i64`…): `None` when empty, `"<label>: ?"` when it is not
/// a number or does not fit `T`.
fn num_of<T: TryFrom<i64>>(v: &Values, k: &str, label: K, lang: Lang) -> Result<Option<T>, String> {
    let bad = || format!("{}: ?", t(lang, label));
    match v.num(k).map_err(|_| bad())? {
        None => Ok(None),
        Some(n) => T::try_from(n).map(Some).map_err(|_| bad()),
    }
}

/// Entries of an instance's action menu, in Horizon's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    ConfirmResize,
    RevertResize,
    Snapshot,
    AssociateIp,
    AttachInterface,
    DetachInterface,
    Edit,
    /// The server's groups on all its ports at once.
    EditSecurityGroups,
    UpdateMetadata,
    AttachVolume,
    EditPortSecurityGroups,
    Rescue,
    Unrescue,
    Pause,
    Unpause,
    Suspend,
    Resume,
    Shelve,
    Unshelve,
    Resize,
    Lock,
    Unlock,
    SoftReboot,
    HardReboot,
    ShutOff,
    Start,
    Rebuild,
    Delete,
}

/// Which actions an instance offers, like Horizon's `allowed()` checks:
/// Confirm/Revert first while `VERIFY_RESIZE`, Unshelve only when shelved,
/// Unrescue only in `RESCUE`… While a task runs only Edit, (Un)lock and Delete
/// remain. `locked: None` (unknown) offers both Lock and Unlock. A `DELETED` instance (*Show
/// deleted*) offers nothing: Nova only keeps its record.
pub fn allowed(status: &str, locked: Option<bool>, busy: bool) -> Vec<Op> {
    use Op::*;
    const RUNNING: &[&str] = &["ACTIVE", "SHUTOFF", "PAUSED", "SUSPENDED"];
    let s = status.to_ascii_uppercase();
    if s == "DELETED" {
        return Vec::new();
    }
    let is = |list: &[&str]| list.contains(&s.as_str());
    let lock = match locked {
        Some(true) => vec![Unlock],
        Some(false) => vec![Lock],
        None => vec![Lock, Unlock],
    };
    let mut ops = Vec::new();
    if busy {
        ops.push(Edit);
        ops.extend(lock);
        ops.push(Delete);
        return ops;
    }
    if s == "VERIFY_RESIZE" {
        ops.extend([ConfirmResize, RevertResize]);
    }
    if is(RUNNING) {
        ops.extend([Snapshot, AssociateIp]);
    }
    if is(&["ACTIVE", "SHUTOFF", "PAUSED"]) {
        ops.extend([AttachInterface, DetachInterface]);
    }
    ops.push(Edit);
    // A shelved-offloaded server's ports are unbound; Horizon hides it there too.
    if !is(&["SHELVED", "SHELVED_OFFLOADED"]) {
        ops.push(EditSecurityGroups);
    }
    // Next to the instance-wide one, so both ways of editing groups sit together.
    ops.push(EditPortSecurityGroups);
    ops.push(UpdateMetadata);
    if is(RUNNING) {
        ops.push(AttachVolume);
    }
    if is(&["ACTIVE", "SHUTOFF"]) {
        ops.push(Rescue);
    }
    if s == "RESCUE" {
        ops.push(Unrescue);
    }
    match s.as_str() {
        "ACTIVE" => ops.extend([Pause, Suspend]),
        "PAUSED" => ops.push(Unpause),
        "SUSPENDED" => ops.push(Resume),
        _ => {}
    }
    if is(RUNNING) {
        ops.push(Shelve);
    }
    if is(&["SHELVED", "SHELVED_OFFLOADED"]) {
        ops.push(Unshelve);
    }
    if is(&["ACTIVE", "SHUTOFF"]) {
        ops.push(Resize);
    }
    ops.extend(lock);
    if s == "ACTIVE" {
        ops.extend([SoftReboot, HardReboot, ShutOff]);
    } else if is(&["SHUTOFF", "PAUSED", "SUSPENDED", "ERROR", "RESCUE"]) {
        ops.push(HardReboot);
    }
    if s == "SHUTOFF" {
        ops.push(Start);
    }
    if is(&["ACTIVE", "SHUTOFF"]) {
        ops.push(Rebuild);
    }
    ops.push(Delete);
    // A stopped instance's split button offers *Start Instance* (Horizon's
    // primary action there), not *Create Snapshot*.
    if let Some(i) = ops.iter().position(|o| *o == Start) {
        let start = ops.remove(i);
        ops.insert(0, start);
    }
    ops
}

/// Confirmation for a bulk delete: lists every selected name and runs one
/// [`OsAction::Batch`], so the server reports each item separately.
pub fn bulk_delete(lang: Lang, title: K, items: Vec<(String, String)>, make: impl Fn(String) -> OsAction) -> Dialog {
    bulk(lang, title, items, make, true)
}

/// A bulk action over `(id, name)` pairs; destructive ones are red and warn
/// that they cannot be undone.
pub fn bulk(
    lang: Lang,
    title: K,
    items: Vec<(String, String)>,
    make: impl Fn(String) -> OsAction,
    danger: bool,
) -> Dialog {
    let names: Vec<String> = items.iter().map(|(_, n)| n.clone()).collect();
    let too_many = items.len() > MAX_BATCH;
    let batch = OsAction::Batch(items.into_iter().map(|(id, n)| (n, make(id))).collect());
    let title_key = title;
    let title = t(lang, title);
    let mut d = Dialog::form(title, title, vec![], move |_| {
        if too_many {
            Err(t(lang, K::TooManySelected).to_string())
        } else {
            Ok(batch.clone())
        }
    });
    d.intro = vec![t(lang, K::YouSelected).into()];
    d.selection = names;
    if danger {
        d.intro.push(t(lang, K::CannotBeUndone).into());
    }
    // What a Barbican delete takes with it.
    match title_key {
        K::DeleteSecrets => d.intro.push(t(lang, K::SecretInUse).into()),
        K::DeleteContainers => d.intro.push(t(lang, K::ContainerKeepsSecrets).into()),
        _ => {}
    }
    d.danger = danger;
    d
}

#[cfg(test)]
mod tests {
    use super::testing::*;
    use super::*;

    #[test]
    fn num_of_rejects_what_does_not_fit_the_type() {
        let v = vals(&[("a", "65535"), ("b", "65536"), ("c", "-1"), ("d", "x"), ("e", "")]);
        let l = Lang::EnUs;
        assert_eq!(num_of::<u16>(&v, "a", K::Port, l), Ok(Some(65535)));
        assert_eq!(num_of::<u16>(&v, "b", K::Port, l), Err("Port: ?".into()));
        assert_eq!(num_of::<u32>(&v, "b", K::Port, l), Ok(Some(65536)));
        assert_eq!(num_of::<u32>(&v, "c", K::Port, l), Err("Port: ?".into()));
        assert_eq!(num_of::<i64>(&v, "c", K::Port, l), Ok(Some(-1)));
        assert_eq!(num_of::<u32>(&v, "d", K::Port, l), Err("Port: ?".into()));
        assert_eq!(num_of::<u32>(&v, "e", K::Port, l), Ok(None));
        assert_eq!(num_of::<u32>(&v, "missing", K::Port, l), Ok(None));
    }

    #[test]
    fn bulk_delete_lists_every_name_and_batches_in_order() {
        let items = vec![
            ("v1".to_string(), "data".to_string()),
            ("v2".to_string(), "logs".to_string()),
        ];
        let d = bulk_delete(Lang::EnUs, K::DeleteVolumes, items, |id| OsAction::VolumeDelete { id });
        assert!(d.danger);
        assert_eq!(d.selection, ["data", "logs"], "one bullet per name");
        let OsAction::Batch(b) = (d.build)(&vals(&[])).unwrap() else {
            panic!()
        };
        assert_eq!(b[1], ("logs".to_string(), OsAction::VolumeDelete { id: "v2".into() }));
        let many = (0..=MAX_BATCH).map(|i| (i.to_string(), i.to_string())).collect();
        let d = bulk_delete(Lang::EnUs, K::DeleteVolumes, many, |id| OsAction::VolumeDelete { id });
        assert!((d.build)(&vals(&[])).is_err());
    }

    #[test]
    fn allowed_actions_follow_horizon() {
        use Op::*;
        assert!(
            allowed("DELETED", Some(false), false).is_empty(),
            "a deleted row offers nothing"
        );
        assert!(allowed("deleted", None, true).is_empty());
        let a = allowed("VERIFY_RESIZE", Some(false), false);
        assert_eq!(a[..2], [ConfirmResize, RevertResize], "confirm/revert come first");
        assert!(!allowed("ACTIVE", Some(false), false).contains(&ConfirmResize));
        assert!(allowed("SHELVED_OFFLOADED", Some(false), false).contains(&Unshelve));
        assert!(!allowed("ACTIVE", Some(false), false).contains(&Unshelve));
        let active = allowed("ACTIVE", Some(false), false);
        for op in [
            Resize,
            Rebuild,
            Shelve,
            Rescue,
            AttachInterface,
            AssociateIp,
            Pause,
            SoftReboot,
        ] {
            assert!(active.contains(&op), "{op:?}");
        }
        assert!(allowed("RESCUE", Some(false), false).contains(&Unrescue));
        assert!(!active.contains(&Unrescue));
        let shelved = allowed("SHELVED", Some(false), false);
        for op in [Resize, Rebuild, Snapshot, Pause, HardReboot, AttachInterface] {
            assert!(!shelved.contains(&op), "{op:?} on a shelved instance");
        }
        assert_eq!(
            allowed("ACTIVE", Some(true), true),
            [Edit, Unlock, Delete],
            "busy: almost nothing"
        );
        assert_eq!(
            allowed("SHUTOFF", Some(false), false)[0],
            Start,
            "start first when stopped"
        );
        assert_eq!(allowed("ACTIVE", Some(false), false)[0], Snapshot);
        assert_eq!(allowed("BUILD", None, true), [Edit, Lock, Unlock, Delete]);
        for s in ["ACTIVE", "SHUTOFF", "ERROR", "SHELVED", "VERIFY_RESIZE"] {
            assert_eq!(
                allowed(s, Some(false), false).last(),
                Some(&Delete),
                "{s}: delete is last"
            );
        }
    }

    /// Longest field footnote (`Field::help`), in characters: a longer one keeps a short sentence
    /// and moves the rest into the field's (i) (`Field::tip`). Spanish runs about 15 % longer.
    const FOOTNOTE_MAX: (usize, usize) = (90, 105);

    /// Footnotes that stay visible however long: they warn about a consequence or a precondition
    /// the user must read before submitting, which an (i) would hide.
    const LONG_FOOTNOTES: &[K] = &[
        K::GeneratedKeyHelp,
        K::PublicKeyHelp,
        K::ImageFileHelp,
        K::UnrestrictedHelp,
        K::DeleteGroupVolumesHelp,
        K::ResetStatusHelp,
        K::MigrateHelp,
        K::IncrementalBackupHelp,
        // Which way a firewall policy filters, with an example each: *Create Firewall Group*
        // has no (i) there.
        K::HelpIngressPolicy,
        K::HelpEgressPolicy,
    ];

    /// Footnote keys that reach `Field::help` through a variable rather than in the call.
    const INDIRECT_HELP: &[K] = &[
        K::TimeoutClientDataHelp,
        K::TimeoutTcpInspectHelp,
        K::TimeoutMemberConnectHelp,
        K::TimeoutMemberDataHelp,
        K::RouterChangeWhileDown,
        K::PortHelp,
        K::PortOrRangeHelp,
        K::MetadataHelp,
        K::ExtraSpecsHelp,
        K::CloneGroupHelp,
        K::CreateGroupFromSnapshotHelp,
    ];
    /// How many `.help(…)` calls on fields take such a variable.
    const INDIRECT_CALLS: usize = 7;

    /// The dialog builders' sources, read by the footnote guard.
    const SOURCES: &[(&str, &str)] = &[
        ("admin_compute.rs", include_str!("admin_compute.rs")),
        ("admin_storage.rs", include_str!("admin_storage.rs")),
        ("alarms.rs", include_str!("alarms.rs")),
        ("firewall.rs", include_str!("firewall.rs")),
        ("floating_ips.rs", include_str!("floating_ips.rs")),
        ("identity.rs", include_str!("identity.rs")),
        ("images.rs", include_str!("images.rs")),
        ("instances.rs", include_str!("instances.rs")),
        ("key_manager.rs", include_str!("key_manager.rs")),
        ("networks.rs", include_str!("networks.rs")),
        ("octavia.rs", include_str!("octavia.rs")),
        ("octavia_parts.rs", include_str!("octavia_parts.rs")),
        ("qos.rs", include_str!("qos.rs")),
        ("quotas.rs", include_str!("quotas.rs")),
        ("routers.rs", include_str!("routers.rs")),
        ("security_groups.rs", include_str!("security_groups.rs")),
        ("stacks.rs", include_str!("stacks.rs")),
        ("trunks.rs", include_str!("trunks.rs")),
        ("volumes.rs", include_str!("volumes.rs")),
        // The alarm wizard's time windows editor draws its own (i).
        ("../time_windows.rs", include_str!("../time_windows.rs")),
    ];

    /// The footnote keys written in the fields' `.help(tr(K::…))` / `.help(t(lang, K::…))` calls
    /// (step help lines, `Step::help`, are left out: they stay shown), the string literals, and
    /// the number of calls that pass a variable.
    fn field_footnotes() -> (Vec<(&'static str, String)>, Vec<&'static str>, usize) {
        let (mut keys, mut literals, mut indirect) = (vec![], vec![], 0);
        for (file, src) in SOURCES {
            let code = src.split("#[cfg(test)]").next().unwrap_or(src);
            for (at, _) in code.match_indices(".help(") {
                let before = &code[..at];
                if before.rfind("Step::new(") > before.rfind("Field::") {
                    continue;
                }
                let arg = code[at + ".help(".len()..].trim_start();
                let inner = arg.strip_prefix("tr(").or_else(|| {
                    arg.strip_prefix("t(")
                        .map(|a| a.trim_start().trim_start_matches("lang,"))
                });
                match inner.map(str::trim_start).and_then(|a| a.strip_prefix("K::")) {
                    Some(k) => {
                        let name: String = k.chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
                        keys.push((*file, name));
                    }
                    None if arg.starts_with('"') => literals.push(arg[1..].split('"').next().unwrap_or("")),
                    None => indirect += 1,
                }
            }
        }
        (keys, literals, indirect)
    }

    #[test]
    fn field_footnotes_are_short_unless_they_warn() {
        let (written, literals, indirect) = field_footnotes();
        assert!(written.len() > 100, "the guard finds the footnotes: {}", written.len());
        assert_eq!(
            indirect, INDIRECT_CALLS,
            "a field's `.help(…)` takes a variable: add its keys to INDIRECT_HELP and count it"
        );
        let by_name: std::collections::HashMap<String, K> = K::ALL.iter().map(|k| (format!("{k:?}"), *k)).collect();
        let mut used: Vec<(&str, K)> = written.iter().map(|(f, n)| (*f, by_name[n])).collect();
        used.extend(INDIRECT_HELP.iter().map(|k| ("(indirect)", *k)));
        let (en_max, es_max) = FOOTNOTE_MAX;
        let long: Vec<String> = used
            .iter()
            .filter(|(_, k)| !LONG_FOOTNOTES.contains(k))
            .filter_map(|(f, k)| {
                let (en, es) = (t(Lang::EnUs, *k).chars().count(), t(Lang::EsEs, *k).chars().count());
                (en > en_max || es > es_max).then(|| format!("{f}: {k:?} ({en}, {es})"))
            })
            .collect();
        assert!(
            long.is_empty(),
            "footnotes over {FOOTNOTE_MAX:?} characters: keep a short sentence, move the rest into .tip(…): {long:#?}"
        );
        for l in literals {
            assert!(l.chars().count() <= en_max, "literal footnote too long: {l}");
        }
        for k in LONG_FOOTNOTES {
            assert!(used.iter().any(|(_, u)| u == k), "{k:?} is no longer a field footnote");
        }
    }

    #[test]
    fn every_tip_is_used_and_fits_its_popover() {
        let code: String = SOURCES.iter().map(|(_, s)| *s).collect();
        for k in K::ALL {
            let name = format!("{k:?}");
            if !name.starts_with("Tip") || name.chars().nth(3).is_some_and(|c| c.is_lowercase()) {
                continue;
            }
            assert!(code.contains(&format!("K::{name}")), "{name} is in no dialog");
            for lang in Lang::ALL {
                let lines = t(lang, *k).lines().count();
                assert!(
                    lines <= 10,
                    "{name} ({lang:?}) has {lines} lines: split it across fields"
                );
            }
        }
    }
}
