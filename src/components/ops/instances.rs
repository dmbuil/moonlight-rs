//! Instances: the launch wizard, row actions, ports and interfaces.

use super::*;
use crate::components::controls::RadioStyle;
use crate::components::dialog::prefs;
use crate::components::dialog::{FieldWidth, Look};

// Launch wizard rules, following Horizon's *Launch Instance*.

/// The boot source is an image or an instance snapshot (a Glance image either way), so the
/// *Create New Volume* choice and the image's size rules apply.
fn image_like(v: &Vals) -> bool {
    matches!(v.get("source").map(String::as_str), Some("image" | "instance_snapshot"))
}

/// Nova creates a volume from the image to boot from (*Create New Volume* = Yes).
fn creates_volume(v: &Vals) -> bool {
    image_like(v) && v.get("create_volume").map(String::as_str) == Some("true")
}

/// The root disk is a volume (so the flavor's disk does not matter).
fn boots_from_volume(v: &Vals) -> bool {
    !image_like(v) || creates_volume(v)
}

/// The set the *Source* step's table lists for the chosen boot source.
fn source_set(v: &Vals) -> Option<ChoiceSet> {
    match v.get("source").map(String::as_str) {
        Some("image") => Some(ChoiceSet::LaunchImages),
        Some("instance_snapshot") => Some(ChoiceSet::InstanceSnapshots),
        Some("volume") => Some(ChoiceSet::AvailableVolumes),
        Some("volume_snapshot") => Some(ChoiceSet::VolumeSnapshots),
        _ => None,
    }
}

/// The choice of `set` whose value is `id`, once the set has loaded.
pub(super) fn chosen<'a>(sets: &'a Sets, set: Option<ChoiceSet>, id: Option<&String>) -> Option<&'a Choice> {
    sets.get(&set?)?.iter().find(|c| Some(&c.value) == id)
}

/// Sizing facts of the selected image (none for volume sources).
fn image_facts<'a>(v: &Vals, sets: &'a Sets) -> Option<&'a Facts> {
    image_like(v)
        .then(|| chosen(sets, source_set(v), v.get("source_id")).map(|c| &c.facts))
        .flatten()
}

/// Raises *Volume Size (GB)* to the image's minimum and, when *Create New Volume* is Yes, to the
/// flavor's root disk (0 = "image size" asks nothing). Never lowers a bigger size.
fn raise_volume_size(v: &mut Vals, sets: &Sets) {
    let image = image_facts(v, sets).map(min_volume_gb);
    let flavor = creates_volume(v)
        .then(|| chosen(sets, Some(ChoiceSet::Flavors), v.get("flavor")))
        .flatten()
        .and_then(|f| f.facts.disk_gb)
        .and_then(|gb| u32::try_from(gb).ok())
        .filter(|&gb| gb > 0);
    let Some(min) = image.max(flavor) else { return };
    let cur = v
        .get("volume_size")
        .and_then(|s| s.trim().parse::<u32>().ok())
        .unwrap_or(0);
    v.insert("volume_size".into(), cur.max(min).to_string());
}

/// What is wrong with the *Metadata* rows, in the user's language: a row without a key, or
/// whatever else `validate_metadata` refuses.
fn metadata_problem(lang: Lang, pairs: &[(String, String)]) -> Option<String> {
    validate_metadata(pairs).err()?;
    let key = if pairs.iter().any(|(k, _)| k.trim().is_empty()) {
        K::MetadataNeedsKey
    } else {
        K::MetadataBadKeys
    };
    Some(t(lang, key).to_string())
}

/// Why a flavor is too small for the image: under the field and as its tooltip in the table.
fn flavor_message(lang: Lang, issue: FlavorIssue) -> String {
    match issue {
        FlavorIssue::Ram(mb) => crate::i18n::flavor_needs_ram(lang, mb),
        FlavorIssue::Disk(gb) => crate::i18n::flavor_needs_disk(lang, gb),
    }
}

/// Horizon's *Launch Instance* wizard, shaped by `[launch]` in `moonlight.conf`. Without its
/// *Scheduler Hints* step: end customers have no use for them.
pub fn launch_dialog(lang: Lang) -> Dialog {
    launch_with(lang, &crate::components::dialog::prefs().launch, None)
}

/// The *Boot Source* choices, in Horizon's order; `[launch]` can turn some off.
const BOOT_SOURCES: [(&str, K); 4] = [
    ("image", K::BootImage),
    ("instance_snapshot", K::BootInstanceSnapshot),
    ("volume", K::BootVolume),
    ("volume_snapshot", K::BootVolumeSnapshot),
];

/// `preset`: the source of a *Launch as Instance* row, offered even when
/// `[launch]` disables it for the wizard.
fn launch_with(lang: Lang, p: &crate::prefs::LaunchPrefs, preset: Option<&str>) -> Dialog {
    let tr = |k| t(lang, k).to_string();
    let offered = p.sources();
    let sources: Vec<(&str, K)> = BOOT_SOURCES
        .iter()
        .copied()
        .filter(|(s, _)| offered.contains(s) || preset == Some(*s))
        .collect();
    let first_source = sources.first().map(|(s, _)| *s).unwrap_or("image");
    // The wizard picks from one searchable list, not the two tables.
    let list = || Look::List { families: None };
    let key_pair = Field::pick("key_name", tr(K::KeyPair), Source::Set(ChoiceSet::KeyPairs))
        .tip(tr(K::TipLaunchKeyPair))
        .empty_label(tr(K::NoKeyPair))
        .look(list())
        .creator(tr(K::CreateKeyPair), super::images::generate_keypair_dialog)
        .creator(tr(K::ImportPublicKey), super::images::import_keypair_dialog);
    let mut fields = vec![
        // Details
        Field::text("name", tr(K::InstanceName))
            .required()
            .floating()
            .width(FieldWidth::L),
        Field::text("description", tr(K::Description))
            .floating()
            .width(FieldWidth::L),
        Field::select("az", tr(K::AvailabilityZone), Source::Set(ChoiceSet::ComputeZones))
            .empty_label(tr(K::AnyAvailabilityZone))
            .tip(tr(K::TipLaunchAz))
            .look(Look::Radios(RadioStyle::Zones)),
        Field::number("count", tr(K::Count), 1)
            .value("1")
            .required()
            .tip(tr(K::TipLaunchCount))
            .look(Look::Counter { max: 100 }),
        // Source
        Field::select("source", tr(K::BootSource), options(&sources, lang))
            .value(first_source)
            .required()
            .tip(tr(K::TipBootSource))
            .look(Look::Radios(RadioStyle::Cards(
                [
                    ("image", K::BootImageNote),
                    ("instance_snapshot", K::BootInstanceSnapshotNote),
                    ("volume", K::BootVolumeNote),
                    ("volume_snapshot", K::BootVolumeSnapshotNote),
                ]
                .iter()
                .map(|(v, k)| (v.to_string(), tr(*k)))
                .collect(),
            ))),
        // `[launch] create_volume`: the production cloud boots from volume, so Yes by default.
        // `hide_create_volume` fixes that choice: the field is not shown but still submitted, so
        // the volume rows and the size rules below keep reading it.
        {
            let f = Field::yes_no("create_volume", tr(K::CreateNewVolume), p.create_volume)
                .show_if(image_like)
                .tip(tr(K::TipCreateNewVolume))
                .look(Look::Switch)
                .short();
            if p.hide_create_volume { f.fixed() } else { f }
        },
        Field::number("volume_size", tr(K::VolumeSize), 1)
            .value("1")
            .required()
            .show_if(creates_volume)
            .tip(tr(K::TipLaunchVolumeSize))
            .floating()
            .suffix("GB")
            .width(FieldWidth::Xs)
            .short(),
        Field::yes_no("delete_on_terminate", tr(K::DeleteOnTerminate), false)
            .show_if(boots_from_volume)
            .tip(tr(K::TipDeleteOnTerminate))
            .look(Look::Switch)
            .short(),
        Field::pick(
            "source_id",
            tr(K::SourceItem),
            Source::Switch(
                "source",
                vec![
                    ("image", ChoiceSet::LaunchImages),
                    ("instance_snapshot", ChoiceSet::InstanceSnapshots),
                    ("volume", ChoiceSet::AvailableVolumes),
                    ("volume_snapshot", ChoiceSet::VolumeSnapshots),
                ],
            ),
        )
        .required()
        .look(list()),
        Field::pick("flavor", tr(K::Flavor), Source::Set(ChoiceSet::Flavors))
            .required()
            .tip(tr(K::TipLaunchFlavor))
            .look(Look::List {
                families: Some(p.flavor_families.clone()),
            }),
        Field::pick_many("networks", tr(K::Networks), Source::Set(ChoiceSet::Networks))
            .tip(tr(K::TipLaunchNetworks))
            .look(list()),
        Field::pick_many("ports", tr(K::Ports), Source::Set(ChoiceSet::FreePorts))
            .tip(tr(K::TipLaunchPorts))
            .look(list()),
        Field::pick_many(
            "security_groups",
            tr(K::SecurityGroups),
            Source::Set(ChoiceSet::SecurityGroups),
        )
        .value("default")
        .tip(tr(K::TipLaunchSecurityGroups))
        .look(list()),
        if p.requires_keypair {
            key_pair.required()
        } else {
            key_pair
        },
        // Configuration
        Field::area("user_data", tr(K::CustomizationScript))
            .from_file(MAX_USER_DATA_BYTES)
            .tip(tr(K::TipCustomizationScript))
            .width(FieldWidth::Xl),
        disk_partition_field(lang),
        Field::check("config_drive", tr(K::ConfigDrive), p.config_drive)
            .tip(tr(K::TipConfigDrive))
            .look(Look::Switch),
        Field::pick("server_group", tr(K::ServerGroup), Source::Set(ChoiceSet::ServerGroups))
            .tip(tr(K::TipLaunchServerGroup))
            .empty_label(tr(K::NoServerGroup))
            .look(list()),
        // Metadata
        Field::key_values("metadata", tr(K::Metadata), &[]).catalog("OS::Nova::Server"),
    ];
    let mut config_step = vec!["user_data", "disk_partition", "config_drive"];
    if p.can_set_password {
        fields.push(
            Field::password("admin_pass", tr(K::AdminPassword))
                .help(tr(K::AdminPasswordHelp))
                .width(FieldWidth::M),
        );
        config_step.push("admin_pass");
    }
    let steps = vec![
        Step::new(tr(K::StepDetails), &["name", "description", "az", "count"])
            .help(tr(K::DetailsHelp))
            .required(),
        Step::new(
            tr(K::StepSource),
            &[
                "source",
                "create_volume",
                "volume_size",
                "delete_on_terminate",
                "source_id",
            ],
        )
        .help(tr(K::SourceHelp))
        .required(),
        Step::new(tr(K::Flavor), &["flavor"]).help(tr(K::FlavorHelp)).required(),
        Step::new(tr(K::Networks), &["networks"])
            .help(tr(K::NetworksHelp))
            .required(),
        Step::new(tr(K::StepNetworkPorts), &["ports"]).help(tr(K::PortsHelp)),
        Step::new(tr(K::SecurityGroups), &["security_groups"]).help(tr(K::SecurityGroupsHelp)),
        {
            let s = Step::new(tr(K::KeyPair), &["key_name"]).help(tr(K::KeyPairHelp));
            if p.requires_keypair { s.required() } else { s }
        },
        Step::new(tr(K::StepConfiguration), &config_step).help(tr(K::ConfigurationHelp)),
        Step::new(tr(K::StepServerGroups), &["server_group"]).help(tr(K::ServerGroupsHelp)),
        Step::new(tr(K::Metadata), &["metadata"]).help(tr(K::LaunchMetadataHelp)),
    ];
    Dialog::form(tr(K::LaunchInstance), tr(K::LaunchInstance), fields, move |v| {
        let source = match v.get("source").as_str() {
            "volume" => BootSource::Volume,
            "volume_snapshot" => BootSource::VolumeSnapshot,
            // An instance snapshot is an image.
            _ => BootSource::Image,
        };
        let create_volume = source == BootSource::Image && v.flag("create_volume");
        Ok(OsAction::ServerLaunch(LaunchSpec {
            name: req(v, "name", K::InstanceName, lang)?,
            availability_zone: v.opt("az"),
            count: num_of::<u32>(v, "count", K::Count, lang)?.unwrap_or(1),
            source,
            source_id: req(v, "source_id", K::SourceItem, lang)?,
            create_volume,
            volume_size_gb: if create_volume {
                num_of::<u32>(v, "volume_size", K::VolumeSizeGb, lang)?
            } else {
                None
            },
            delete_volume_on_terminate: v.flag("delete_on_terminate"),
            flavor_id: req(v, "flavor", K::Flavor, lang)?,
            network_ids: v.list("networks"),
            port_ids: v.list("ports"),
            security_groups: v.list("security_groups"),
            key_name: v.opt("key_name"),
            server_group_id: v.opt("server_group"),
            description: v.opt("description"),
            user_data: Some(v.0.get("user_data").cloned().unwrap_or_default()).filter(|u| !u.trim().is_empty()),
            config_drive: v.flag("config_drive"),
            manual_disk_partition: v.get("disk_partition") == "manual",
            admin_pass: Some(v.0.get("admin_pass").cloned().unwrap_or_default()).filter(|p| !p.is_empty()),
            metadata: validate_metadata(&v.pairs("metadata")).map_err(|e| invalid(lang, e))?,
        }))
    })
    .wizard(steps)
    .on_change(|name, v, sets| match name {
        // Like Horizon: a new source type clears the allocated item…
        "source" => {
            v.insert("source_id".into(), String::new());
        }
        // …and allocating an image, a flavor, or turning *Create New Volume* on raises the
        // volume size to what they need, never lowers it.
        "source_id" | "flavor" | "create_volume" => raise_volume_size(v, sets),
        _ => {}
    })
    .check(move |v, sets| {
        let mut out = Vec::new();
        if creates_volume(v) {
            let min = image_facts(v, sets).map(min_volume_gb).unwrap_or(1);
            let size = v
                .get("volume_size")
                .and_then(|s| s.trim().parse::<u32>().ok())
                .unwrap_or(0);
            if size < min {
                out.push(("volume_size", crate::i18n::volume_min(lang, min)));
            }
        }
        if let Some(f) = chosen(sets, Some(ChoiceSet::Flavors), v.get("flavor"))
            && let Some(issue) = flavor_issue(&f.facts, image_facts(v, sets), boots_from_volume(v))
        {
            out.push(("flavor", flavor_message(lang, issue)));
        }
        let none = |k: &str| v.get(k).is_none_or(|x| x.trim().is_empty());
        if none("networks") && none("ports") {
            out.push(("networks", t(lang, K::NetworkOrPort).to_string()));
        }
        if v.get("user_data").is_some_and(|u| u.len() > MAX_USER_DATA_BYTES) {
            out.push(("user_data", t(lang, K::UserDataTooBig).to_string()));
        }
        let pairs: Vec<(String, String)> = v
            .get("metadata")
            .and_then(|m| serde_json::from_str(m).ok())
            .unwrap_or_default();
        if let Some(problem) = metadata_problem(lang, &pairs) {
            out.push(("metadata", problem));
        }
        out
    })
    .block(move |name, c, v, sets| {
        (name == "flavor")
            .then(|| flavor_issue(&c.facts, image_facts(v, sets), boots_from_volume(v)))
            .flatten()
            .map(|i| flavor_message(lang, i))
    })
}

/// The instance's menu (row and detail header): Horizon's actions allowed in its
/// state, minus those the cloud is too old for or that can't apply (no ports).
pub fn instance_items(lang: Lang, inst: &Instance) -> Vec<MenuItem> {
    let busy = crate::components::widgets::is_busy(inst.task_state.as_deref(), &inst.status);
    let c = caps();
    let ops: Vec<Op> = allowed(&inst.status, Some(inst.locked), busy)
        .into_iter()
        // Version-dependent actions hide on clouds that are too old.
        .filter(|op| *op != Op::Rebuild || needs::REBUILD.met(&c))
        // Without ports Nova has nowhere to put a group and answers 400.
        .filter(|op| *op != Op::EditSecurityGroups || !inst.addresses.is_empty())
        .collect();
    let mut items: Vec<MenuItem> = ops.iter().map(|op| instance_item(lang, inst, *op)).collect();
    insert_view_links(&mut items, &ops, lang, inst, prefs().console.enabled);
    items
}

/// Puts Horizon's *Console* and *View Log* shortcuts into a row menu, after *Edit Port
/// Security Groups*, or after *Edit* where that is not offered (Admin, or a task running).
/// `ops` are the entries `items` was built from. The links open the instance's page on that
/// tab, so they follow what the tabs accept: `console` is `[console] enabled`, the console
/// needs an `ACTIVE` instance, and a deleted one has neither. Returns how many it added.
pub(super) fn insert_view_links(
    items: &mut Vec<MenuItem>,
    ops: &[Op],
    lang: Lang,
    inst: &Instance,
    console: bool,
) -> usize {
    if !console || matches!(inst.status.as_str(), "DELETED" | "SOFT_DELETED") {
        return 0;
    }
    let after = |op| ops.iter().position(|o| *o == op).map(|i| i + 1);
    let Some(at) = after(Op::EditPortSecurityGroups).or_else(|| after(Op::Edit)) else {
        return 0;
    };
    let link = |label, tab: &str| MenuItem::link(t(lang, label), format!("/project/instances/{}?tab={tab}", inst.id));
    let mut links = Vec::new();
    if inst.status == "ACTIVE" {
        links.push(link(K::ConsoleTab, "console"));
    }
    links.push(link(K::ViewLog, "log"));
    let added = links.len();
    items.splice(at..at, links);
    added
}

/// *Disk Partition* (`OS-DCF:diskConfig`) of *Launch*, *Resize* and *Rebuild Instance*,
/// *Automatic* unless preset.
fn disk_partition_field(lang: Lang) -> Field {
    Field::select(
        "disk_partition",
        t(lang, K::DiskPartition),
        options(&[("auto", K::Automatic), ("manual", K::Manual)], lang),
    )
    .value("auto")
    .required()
    .tip(t(lang, K::TipDiskPartition))
    .look(Look::Radios(RadioStyle::Chips))
}

/// The value of [`disk_partition_field`] for a server's current setting.
fn disk_value(manual: Option<bool>) -> &'static str {
    if manual == Some(true) { "manual" } else { "auto" }
}

/// The disk setting to send: only one that differs from the server's, so that leaving the
/// field alone never changes it.
fn changed_disk(v: &Values, current: Option<bool>) -> Option<bool> {
    let manual = v.get("disk_partition") == "manual";
    (manual != current.unwrap_or(false)).then_some(manual)
}

/// The description to send: only one that was edited, and none where the field is not shown.
fn changed_description(v: &Values, shown: bool, current: &str) -> Option<String> {
    let new = v.get("description");
    (shown && new.trim() != current.trim()).then_some(new)
}

/// The menu entry of one [`Op`] for `inst`: its dialog (one-click actions still confirm, like
/// Horizon) and the `OsAction` it builds. Also used by Admin › Instances.
pub(super) fn instance_item(lang: Lang, inst: &Instance, op: Op) -> MenuItem {
    let tr = |k| t(lang, k).to_string();
    let (id, name) = (inst.id.clone(), inst.name.clone());
    // One-click actions still confirm, like Horizon.
    let simple = |label: K, a: OsAction| {
        let n = name.clone();
        MenuItem::dialog(tr(label), move || {
            Dialog::simple(lang, t(lang, label), n.clone(), a.clone())
        })
    };
    let i = id.clone();
    match op {
        Op::ConfirmResize => simple(K::ConfirmResize, OsAction::ServerConfirmResize { id }),
        Op::RevertResize => simple(K::RevertResize, OsAction::ServerRevertResize { id }),
        Op::Snapshot => MenuItem::dialog(tr(K::CreateSnapshot), move || {
            let i = i.clone();
            Dialog::form(
                t(lang, K::CreateSnapshot),
                t(lang, K::CreateSnapshot),
                vec![
                    Field::text("name", t(lang, K::SnapshotName))
                        .value(format!("{name}-snapshot"))
                        .required(),
                ],
                move |v| {
                    Ok(OsAction::ServerSnapshot {
                        id: i.clone(),
                        name: req(v, "name", K::SnapshotName, lang)?,
                    })
                },
            )
            .intro(t(lang, K::InstanceSnapshotIntro))
        }),
        Op::AssociateIp => MenuItem::dialog(tr(K::AssociateFloatingIp), move || associate_ip_dialog(lang, &i)),
        Op::AttachInterface => MenuItem::dialog(tr(K::AttachInterface), move || attach_interface_dialog(lang, &i)),
        Op::DetachInterface => MenuItem::danger(tr(K::DetachInterface), move || {
            let i = i.clone();
            let mut d = Dialog::form(
                t(lang, K::DetachInterface),
                t(lang, K::DetachInterface),
                vec![
                    Field::select(
                        "port",
                        t(lang, K::Port),
                        Source::Of(ChoiceSet::InstancePorts, i.clone()),
                    )
                    .required(),
                ],
                move |v| {
                    Ok(OsAction::ServerDetachInterface {
                        id: i.clone(),
                        port_id: req(v, "port", K::Port, lang)?,
                    })
                },
            );
            d.danger = true;
            d
        }),
        Op::UpdateMetadata => {
            let i = i.clone();
            metadata_item(lang, "OS::Nova::Server", &inst.metadata, move |metadata, _| {
                OsAction::ServerSetMetadata {
                    id: i.clone(),
                    metadata,
                }
            })
        }
        Op::Edit => {
            let current = inst.description.clone().unwrap_or_default();
            MenuItem::dialog(tr(K::EditInstance), move || {
                let (i, current) = (i.clone(), current.clone());
                let described = needs::SERVER_DESCRIPTION.met(&caps());
                let mut fields = vec![
                    Field::text("name", t(lang, K::InstanceName))
                        .value(name.clone())
                        .required(),
                ];
                if described {
                    fields.push(Field::text("description", t(lang, K::Description)).value(current.clone()));
                }
                Dialog::form(t(lang, K::EditInstance), t(lang, K::Save), fields, move |v| {
                    Ok(OsAction::ServerUpdate {
                        id: i.clone(),
                        name: req(v, "name", K::InstanceName, lang)?,
                        description: changed_description(v, described, &current),
                    })
                })
            })
        }
        Op::AttachVolume => MenuItem::dialog(tr(K::AttachVolume), move || {
            let i = i.clone();
            Dialog::form(
                t(lang, K::AttachVolume),
                t(lang, K::AttachVolume),
                vec![Field::select("volume", t(lang, K::Volume), Source::Set(ChoiceSet::AvailableVolumes)).required()],
                move |v| {
                    Ok(OsAction::ServerAttachVolume {
                        server_id: i.clone(),
                        volume_id: req(v, "volume", K::Volume, lang)?,
                    })
                },
            )
        }),
        Op::EditSecurityGroups => {
            let current = inst.security_groups.clone();
            MenuItem::dialog(tr(K::EditSecurityGroups), move || {
                security_groups_dialog(lang, &i, &current)
            })
        }
        Op::EditPortSecurityGroups => MenuItem::dialog(tr(K::EditPortSecurityGroups), move || {
            port_security_groups_dialog(lang, &i)
        }),
        Op::Rescue => MenuItem::dialog(tr(K::RescueInstance), move || {
            let i = i.clone();
            Dialog::form(
                t(lang, K::RescueInstance),
                t(lang, K::RescueInstance),
                vec![
                    Field::select("image", t(lang, K::RescueImage), Source::Set(ChoiceSet::Images))
                        .help(t(lang, K::RescueImageHelp)),
                ],
                move |v| {
                    Ok(OsAction::ServerRescue {
                        id: i.clone(),
                        image_id: v.opt("image"),
                    })
                },
            )
        }),
        Op::Unrescue => simple(K::UnrescueInstance, OsAction::ServerUnrescue { id }),
        Op::Pause => simple(K::PauseInstance, OsAction::ServerPause { id }),
        Op::Unpause => simple(K::UnpauseInstance, OsAction::ServerUnpause { id }),
        Op::Suspend => simple(K::SuspendInstance, OsAction::ServerSuspend { id }),
        Op::Resume => simple(K::ResumeInstance, OsAction::ServerResume { id }),
        Op::Shelve => simple(K::ShelveInstance, OsAction::ServerShelve { id }),
        Op::Unshelve => {
            let to_zone = needs::UNSHELVE_TO_ZONE.met(&caps());
            MenuItem::dialog(tr(K::UnshelveInstance), move || {
                let i = i.clone();
                let fields = if to_zone {
                    vec![
                        Field::select("az", t(lang, K::AvailabilityZone), Source::Set(ChoiceSet::ComputeZones))
                            .empty_label(t(lang, K::AnyAvailabilityZone))
                            .help(t(lang, K::AnyZone)),
                    ]
                } else {
                    vec![]
                };
                let mut d = Dialog::form(
                    t(lang, K::UnshelveInstance),
                    t(lang, K::UnshelveInstance),
                    fields,
                    move |v| {
                        Ok(OsAction::ServerUnshelve {
                            id: i.clone(),
                            availability_zone: v.opt("az"),
                        })
                    },
                );
                if !to_zone {
                    d.intro = vec![t(lang, K::YouSelected).into()];
                    d.selection = vec![name.clone()];
                }
                d
            })
        }
        Op::Resize => {
            let current = inst.flavor.id.clone();
            let disk = inst.manual_disk_partition;
            MenuItem::dialog(tr(K::ResizeInstance), move || {
                let (i, current) = (i.clone(), current.clone());
                Dialog::form(
                    t(lang, K::ResizeInstance),
                    t(lang, K::ResizeInstance),
                    vec![
                        Field::select("flavor", t(lang, K::NewFlavor), Source::Set(ChoiceSet::Flavors)).required(),
                        disk_partition_field(lang).value(disk_value(disk)),
                    ],
                    move |v| {
                        let flavor_id = req(v, "flavor", K::NewFlavor, lang)?;
                        if flavor_id == current {
                            return Err(t(lang, K::SameFlavor).to_string());
                        }
                        Ok(OsAction::ServerResize {
                            id: i.clone(),
                            flavor_id,
                            manual_disk_partition: changed_disk(v, disk),
                        })
                    },
                )
            })
        }
        Op::Lock => simple(K::LockInstance, OsAction::ServerLock { id }),
        Op::Unlock => simple(K::UnlockInstance, OsAction::ServerUnlock { id }),
        Op::SoftReboot => simple(
            K::SoftReboot,
            OsAction::ServerReboot {
                id,
                kind: RebootKind::Soft,
            },
        ),
        Op::HardReboot => simple(
            K::HardReboot,
            OsAction::ServerReboot {
                id,
                kind: RebootKind::Hard,
            },
        ),
        Op::ShutOff => simple(K::ShutOff, OsAction::ServerStop { id }),
        Op::Start => simple(K::StartInstance, OsAction::ServerStart { id }),
        Op::Rebuild => {
            let current = inst.description.clone().unwrap_or_default();
            let disk = inst.manual_disk_partition;
            MenuItem::danger(tr(K::RebuildInstance), move || {
                let (i, current) = (i.clone(), current.clone());
                let described = needs::SERVER_DESCRIPTION.met(&caps());
                let mut fields = vec![
                    Field::select("image", t(lang, K::BootImage), Source::Set(ChoiceSet::Images))
                        .required()
                        .help(t(lang, K::RebuildHelp)),
                ];
                if described {
                    fields.push(Field::text("description", t(lang, K::Description)).value(current.clone()));
                }
                fields.push(disk_partition_field(lang).value(disk_value(disk)));
                let mut d = Dialog::form(
                    t(lang, K::RebuildInstance),
                    t(lang, K::RebuildInstance),
                    fields,
                    move |v| {
                        Ok(OsAction::ServerRebuild {
                            id: i.clone(),
                            image_id: req(v, "image", K::BootImage, lang)?,
                            description: changed_description(v, described, &current),
                            manual_disk_partition: changed_disk(v, disk),
                        })
                    },
                );
                d.danger = true;
                d
            })
        }
        Op::Delete => MenuItem::danger(tr(K::DeleteInstance), move || {
            Dialog::confirm(
                lang,
                t(lang, K::DeleteInstance),
                name.clone(),
                OsAction::ServerDelete { id: i.clone() },
            )
        }),
    }
}

/// Horizon's *Associate Floating IP* from an instance: an unassociated IP, or
/// a new one from a pool (allocated and associated in one request), to one of
/// the instance's ports.
pub fn associate_ip_dialog(lang: Lang, server_id: &str) -> Dialog {
    let mut fields = associate_ip_fields(lang);
    fields.push(
        Field::select(
            "port",
            t(lang, K::PortToAssociate),
            Source::Of(ChoiceSet::AssociablePorts, server_id.to_string()),
        )
        .required()
        // Search box however few ports there are.
        .searchable(),
    );
    Dialog::form(
        t(lang, K::AssociateFloatingIp),
        t(lang, K::Associate),
        fields,
        move |v| associate_ip_action(v, lang, req(v, "port", K::PortToAssociate, lang)?),
    )
}

/// *Associate Floating IP* to a port that is already known (a load balancer's VIP port): the
/// same choice of an existing free IP or a new one from a pool, without the port field.
pub fn associate_ip_to_port_dialog(lang: Lang, port_id: &str) -> Dialog {
    let port_id = port_id.to_string();
    Dialog::form(
        t(lang, K::AssociateFloatingIp),
        t(lang, K::Associate),
        associate_ip_fields(lang),
        move |v| associate_ip_action(v, lang, port_id.clone()),
    )
}

/// The fields every *Associate Floating IP* dialog starts with: *Allocate new IP*, then the
/// existing IP or the pool, depending on it.
fn associate_ip_fields(lang: Lang) -> Vec<Field> {
    vec![
        Field::check("allocate", t(lang, K::AllocateNewIp), false),
        Field::select("ip", t(lang, K::FloatingIp), Source::Set(ChoiceSet::FreeFloatingIps))
            .required()
            .when("allocate", "false"),
        Field::select("pool", t(lang, K::Pool), Source::Set(ChoiceSet::ExternalNetworks))
            .required()
            .when("allocate", "true"),
    ]
}

/// What the dialogs of [`associate_ip_fields`] send for `port_id`: a new IP from the pool
/// (allocated and associated in one request) or an existing one.
fn associate_ip_action(v: &Values, lang: Lang, port_id: String) -> Result<OsAction, String> {
    Ok(if v.flag("allocate") {
        OsAction::FloatingIpAllocate {
            network_id: req(v, "pool", K::Pool, lang)?,
            description: None,
            port_id: Some(port_id),
            qos_policy_id: None,
            dns_domain: None,
            dns_name: None,
        }
    } else {
        OsAction::FloatingIpAssociate {
            id: req(v, "ip", K::FloatingIp, lang)?,
            port_id,
        }
    })
}

/// *Attach Interface*: a network (with an optional fixed IP) or an existing free port.
pub fn attach_interface_dialog(lang: Lang, server_id: &str) -> Dialog {
    let id = server_id.to_string();
    Dialog::form(
        t(lang, K::AttachInterface),
        t(lang, K::AttachInterface),
        vec![
            Field::select(
                "by",
                t(lang, K::InterfaceSource),
                options(&[("network", K::ByNetwork), ("port", K::ByPort)], lang),
            )
            .value("network")
            .required(),
            Field::select("network", t(lang, K::Network), Source::Set(ChoiceSet::Networks))
                .required()
                .when("by", "network"),
            Field::text("fixed_ip", t(lang, K::FixedIpAddress))
                .help(t(lang, K::FixedIpHelp))
                .when("by", "network"),
            Field::select("port", t(lang, K::Port), Source::Set(ChoiceSet::FreePorts))
                .required()
                .when("by", "port"),
        ],
        move |v| {
            Ok(if v.get("by") == "port" {
                OsAction::ServerAttachInterface {
                    id: id.clone(),
                    network_id: None,
                    port_id: Some(req(v, "port", K::Port, lang)?),
                    fixed_ip: None,
                }
            } else {
                OsAction::ServerAttachInterface {
                    id: id.clone(),
                    network_id: Some(req(v, "network", K::Network, lang)?),
                    port_id: None,
                    fixed_ip: v.opt("fixed_ip"),
                }
            })
        },
    )
}

/// *Edit Security Groups* (Horizon: *Edit Instance* → *Security Groups*): the
/// server's current groups preselected; the change sent is the difference,
/// applied by Nova on every port of the server. Groups go by name, as Nova wants.
pub fn security_groups_dialog(lang: Lang, server_id: &str, current: &[String]) -> Dialog {
    let (id, current) = (server_id.to_string(), current.to_vec());
    Dialog::form(
        t(lang, K::EditSecurityGroups),
        t(lang, K::Save),
        // *Allocated / Available* tables with a filter (name and description), for
        // projects with many groups.
        vec![
            Field::pick_many(
                "groups",
                t(lang, K::SecurityGroups),
                Source::Set(ChoiceSet::SecurityGroups),
            )
            .value(current.join(","))
            .help(t(lang, K::EditSecurityGroupsHelp)),
        ],
        move |v| {
            let (add, remove) = list_diff(&current, &v.list("groups"));
            if add.is_empty() && remove.is_empty() {
                return Err(t(lang, K::NothingChanged).to_string());
            }
            Ok(OsAction::ServerSetSecurityGroups {
                id: id.clone(),
                add,
                remove,
            })
        },
    )
}

/// `(added, removed)` going from `before` to `after`, each in its list's order.
pub(super) fn list_diff(before: &[String], after: &[String]) -> (Vec<String>, Vec<String>) {
    let add = after.iter().filter(|x| !before.contains(x)).cloned().collect();
    let remove = before.iter().filter(|x| !after.contains(x)).cloned().collect();
    (add, remove)
}

/// Horizon's newer *Edit Port Security Groups*: pick a port of the instance,
/// its current groups are preselected, and the port gets exactly the chosen set.
pub fn port_security_groups_dialog(lang: Lang, server_id: &str) -> Dialog {
    Dialog::form(
        t(lang, K::EditPortSecurityGroups),
        t(lang, K::Save),
        vec![
            Field::select(
                "port",
                t(lang, K::Port),
                Source::Of(ChoiceSet::InstancePorts, server_id.to_string()),
            )
            .required(),
            // Same filtered tables as *Edit Security Groups*; the port's groups are
            // preset by `on_change` as the same comma list.
            Field::pick_many(
                "groups",
                t(lang, K::SecurityGroups),
                Source::Set(ChoiceSet::SecurityGroupIds),
            ),
        ],
        move |v| {
            Ok(OsAction::PortSetSecurityGroups {
                id: req(v, "port", K::Port, lang)?,
                security_group_ids: v.list("groups"),
            })
        },
    )
    .on_change(|field, vals, sets| {
        if field == "port" {
            let port = vals.get("port").cloned().unwrap_or_default();
            let groups = sets
                .get(&ChoiceSet::InstancePorts)
                .and_then(|l| l.iter().find(|c| c.value == port))
                .and_then(|c| c.cells.get(1).cloned())
                .unwrap_or_default();
            vals.insert("groups".into(), groups);
        }
    })
}

/// *Launch* / *Launch as Instance* on image, volume and snapshot rows: the
/// launch wizard with the source preselected.
pub fn launch_from(lang: Lang, source: &'static str, source_id: &str) -> Dialog {
    let mut d = launch_with(lang, &crate::components::dialog::prefs().launch, Some(source));
    for f in &mut d.fields {
        match f.name {
            "source" => f.default = source.to_string(),
            "source_id" => f.default = source_id.to_string(),
            _ => {}
        }
    }
    d
}

/// Formats Cinder can upload a volume as, among `[images] disk_formats`
/// (raw when the list leaves none).
pub fn upload_formats(configured: &[String]) -> Vec<&'static str> {
    const CINDER: [&str; 7] = ["raw", "qcow2", "vmdk", "vdi", "vhd", "vhdx", "ploop"];
    let out: Vec<_> = CINDER
        .into_iter()
        .filter(|f| configured.iter().any(|c| c == f))
        .collect();
    if out.is_empty() { vec!["raw"] } else { out }
}

/// Header split button for the selected instances (Horizon's *More Actions*).
pub fn bulk_instance_items(lang: Lang, picked: Vec<(String, String)>) -> Vec<MenuItem> {
    let item = |label: K, make: fn(String) -> OsAction| {
        let p = picked.clone();
        MenuItem::dialog(t(lang, label), move || bulk(lang, label, p.clone(), make, false))
    };
    vec![
        item(K::StartInstances, |id| OsAction::ServerStart { id }),
        item(K::ShutOffInstances, |id| OsAction::ServerStop { id }),
        item(K::SoftRebootInstances, |id| OsAction::ServerReboot {
            id,
            kind: RebootKind::Soft,
        }),
    ]
}

/// `binding:vnic_type` values Horizon offers in *Edit Port*.
const VNIC_TYPES: &[(&str, K)] = &[
    ("normal", K::VnicNormal),
    ("direct", K::VnicDirect),
    ("direct-physical", K::VnicDirectPhysical),
    ("macvtap", K::VnicMacvtap),
    ("baremetal", K::VnicBaremetal),
    ("virtio-forwarder", K::VnicVirtioForwarder),
    ("vdpa", K::VnicVdpa),
    ("smart-nic", K::VnicSmartNic),
    ("remote-managed", K::VnicRemoteManaged),
];

/// The port dialogs' *VNIC Type* (`vnic_type`), on `current` (`normal` when `None`). Needs
/// [`needs::PORT_BINDING`].
pub(super) fn vnic_type_field(lang: Lang, current: Option<&str>) -> Field {
    let mut types: Vec<(String, String)> = VNIC_TYPES
        .iter()
        .map(|(v, k)| (v.to_string(), t(lang, *k).to_string()))
        .collect();
    // Keep a type Horizon doesn't list (e.g. `accelerator-direct`) selectable.
    if let Some(v) = current.filter(|v| !VNIC_TYPES.iter().any(|(x, _)| x == v)) {
        types.push((v.to_string(), v.to_string()));
    }
    Field::select("vnic_type", t(lang, K::VnicType), Source::Static(types))
        .value(current.unwrap_or("normal"))
        .required()
        .tip(t(lang, K::TipVnicType))
        .floating()
        .half()
}

/// The port dialogs' *Port Security* check (`port_security`). Needs [`needs::PORT_SECURITY`].
pub(super) fn port_security_field(lang: Lang, on: bool) -> Field {
    Field::check("port_security", t(lang, K::PortSecurity), on)
        .tip(t(lang, K::TipPortSecurity))
        .look(Look::Switch)
        .half()
}

/// The port dialogs' *Security Groups* (`groups`, IDs), for their second step.
pub(super) fn port_groups_field(lang: Lang) -> Field {
    Field::pick_many(
        "groups",
        t(lang, K::SecurityGroups),
        Source::Set(ChoiceSet::SecurityGroupIds),
    )
    .look(Look::List { families: None })
}

/// Whether the port dialogs' *Security Groups* step is open: port security is on, or the cloud
/// has no `port-security` (no field).
pub(super) fn port_groups_on(v: &Vals) -> bool {
    v.get("port_security").is_none_or(|p| p == "true")
}

/// Horizon's *Edit Port*, two tabs: *Info* (name, admin state, VNIC type, port
/// security) and *Security Groups* (an *Allocated / Available* picker, switched
/// off while port security is off). `groups_first` opens it on the second tab,
/// as Horizon's *Edit Security Groups* does. Sends only what changed
/// ([`PortSettings::changes`]). VNIC type needs `binding`, port security
/// `port-security`.
pub fn edit_port_dialog(lang: Lang, port_id: &str, current: &PortSettings, groups_first: bool) -> Dialog {
    let (id, before) = (port_id.to_string(), current.clone());
    let caps = caps();
    // The switches lead the step, then the name (as in the other wizards).
    let mut fields = vec![
        Field::check("admin_up", t(lang, K::EnableAdminState), current.admin_up)
            .look(Look::Switch)
            .half(),
    ];
    let mut info = vec!["admin_up"];
    if needs::PORT_SECURITY.met(&caps) {
        fields.push(port_security_field(lang, current.port_security));
        info.push("port_security");
    }
    fields.push(
        Field::text("name", t(lang, K::Name))
            .value(current.name.clone())
            .floating()
            .width(FieldWidth::L),
    );
    info.push("name");
    if needs::PORT_BINDING.met(&caps) {
        fields.push(vnic_type_field(lang, current.vnic_type.as_deref()).width(FieldWidth::M));
        info.push("vnic_type");
    }
    fields.push(port_groups_field(lang).value(current.security_group_ids.join(",")));
    let steps = vec![
        Step::new(t(lang, K::StepInfo), &info).help(t(lang, K::EditPortInfoHelp)),
        Step::new(t(lang, K::SecurityGroups), &["groups"])
            .help(t(lang, K::EditPortGroupsHelp))
            .enabled_if(port_groups_on),
    ];
    // A disabled step can't be shown: with port security off, start on *Info*.
    let first = usize::from(groups_first && current.port_security);
    Dialog::form(t(lang, K::EditPort), t(lang, K::Save), fields, move |v| {
        // Fields the cloud doesn't support (or a switched-off step) aren't submitted:
        // keep their current value.
        let after = PortSettings {
            name: v.get("name"),
            admin_up: v.flag("admin_up"),
            vnic_type: v.opt("vnic_type").or_else(|| before.vnic_type.clone()),
            port_security: if v.0.contains_key("port_security") {
                v.flag("port_security")
            } else {
                before.port_security
            },
            security_group_ids: if v.0.contains_key("groups") {
                v.list("groups")
            } else {
                before.security_group_ids.clone()
            },
        };
        before
            .changes(&id, &after)
            .ok_or_else(|| t(lang, K::NothingChanged).to_string())
    })
    .wizard(steps)
    .starting_at(first)
    .sized(DialogSize::Medium)
}

/// The row actions of the instance's *Interfaces* tab, as Horizon: *Edit
/// Security Groups* (the button), *Edit Port*, then *Detach Interface*. The edits
/// need the Neutron port (`Interface::port`); without it only *Detach* remains.
pub fn instance_interface_items(lang: Lang, server_id: &str, it: &Interface) -> Vec<MenuItem> {
    let mut items = vec![];
    if let Some(port) = &it.port {
        let (i, p) = (it.port_id.clone(), port.clone());
        items.push(MenuItem::dialog(t(lang, K::EditSecurityGroups), move || {
            edit_port_dialog(lang, &i, &p, true)
        }));
        let (i, p) = (it.port_id.clone(), port.clone());
        items.push(MenuItem::dialog(t(lang, K::EditPort), move || {
            edit_port_dialog(lang, &i, &p, false)
        }));
    }
    items.push(detach_interface_item(
        lang,
        server_id,
        &it.port_id,
        &it.fixed_ips.join(", "),
    ));
    items
}

/// *Detach Interface* on a row of the instance's Interfaces tab.
pub fn detach_interface_item(lang: Lang, server_id: &str, port_id: &str, label: &str) -> MenuItem {
    let (s, p, l) = (
        server_id.to_string(),
        port_id.to_string(),
        if label.is_empty() { port_id } else { label }.to_string(),
    );
    MenuItem::danger(t(lang, K::DetachInterface), move || {
        Dialog::confirm(
            lang,
            t(lang, K::DetachInterface),
            l.clone(),
            OsAction::ServerDetachInterface {
                id: s.clone(),
                port_id: p.clone(),
            },
        )
    })
}

/// *Detach Volume* for one attachment (instance detail, *Volumes* card).
pub fn detach_volume_item(lang: Lang, server_id: &str, volume_id: &str, volume_name: &str) -> MenuItem {
    let (s, v, n) = (server_id.to_string(), volume_id.to_string(), volume_name.to_string());
    MenuItem::danger(t(lang, K::DetachVolume), move || {
        Dialog::confirm(
            lang,
            t(lang, K::DetachVolume),
            n.clone(),
            OsAction::ServerDetachVolume {
                server_id: s.clone(),
                volume_id: v.clone(),
            },
        )
    })
}

#[cfg(test)]
mod launch_tests {
    use super::super::testing::vals;
    use super::*;

    fn sets() -> Sets {
        let image = |id: &str, bytes: u64, min_disk: i64, min_ram: i64| Choice {
            value: id.into(),
            label: id.into(),
            facts: Facts {
                size_bytes: Some(bytes),
                min_disk_gb: Some(min_disk),
                min_ram_mb: Some(min_ram),
                ..Default::default()
            },
            ..Default::default()
        };
        let flavor = |id: &str, ram: i64, disk: i64| Choice {
            value: id.into(),
            label: id.into(),
            facts: Facts {
                ram_mb: Some(ram),
                disk_gb: Some(disk),
                vcpus: Some(1),
                ..Default::default()
            },
            ..Default::default()
        };
        let mut s = Sets::new();
        s.insert(
            ChoiceSet::LaunchImages,
            vec![
                image("rhel", 7_800_000_000, 20, 2048),
                image("debian", 428_690_000, 0, 0),
            ],
        );
        s.insert(
            ChoiceSet::Flavors,
            vec![flavor("small", 1024, 10), flavor("big", 4096, 50)],
        );
        s
    }

    fn launch_values() -> Vals {
        [
            ("source", "image"),
            ("create_volume", "true"),
            ("volume_size", "1"),
            ("source_id", ""),
            ("networks", "n1"),
        ]
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
    }

    #[test]
    fn allocating_an_image_raises_the_volume_size_like_horizon() {
        let d = launch_dialog(Lang::EnUs);
        let (hook, s) = (d.on_change.clone().unwrap(), sets());
        let mut v = launch_values();
        v.insert("source_id".into(), "rhel".into());
        hook("source_id", &mut v, &s);
        assert_eq!(v["volume_size"], "20");
        // Never lowered: a smaller image keeps the 20 GB.
        v.insert("source_id".into(), "debian".into());
        hook("source_id", &mut v, &s);
        assert_eq!(v["volume_size"], "20");
        // A new source type clears the allocation.
        hook("source", &mut v, &s);
        assert_eq!(v["source_id"], "");
    }

    #[test]
    fn allocating_a_flavor_raises_the_volume_size_to_its_root_disk() {
        let d = launch_dialog(Lang::EnUs);
        let (hook, mut s) = (d.on_change.clone().unwrap(), sets());
        s.get_mut(&ChoiceSet::Flavors).unwrap().push(Choice {
            value: "ephemeral".into(),
            facts: Facts {
                disk_gb: Some(0),
                ..Default::default()
            },
            ..Default::default()
        });
        let mut v = launch_values();
        v.insert("source_id".into(), "debian".into());
        v.insert("volume_size".into(), "20".into());
        let pick = |v: &mut Vals, flavor: &str| {
            v.insert("flavor".into(), flavor.into());
            hook("flavor", v, &s);
        };
        pick(&mut v, "big");
        assert_eq!(v["volume_size"], "50", "20 GB becomes the flavor's 50 GB");
        pick(&mut v, "small");
        assert_eq!(v["volume_size"], "50", "a smaller flavor keeps the larger size");
        pick(&mut v, "ephemeral");
        assert_eq!(v["volume_size"], "50", "root disk 0 changes nothing");
        v.insert("volume_size".into(), "100".into());
        pick(&mut v, "big");
        assert_eq!(v["volume_size"], "100", "a bigger volume is kept");

        // Going back to Source: a new image does not drop below the flavor's disk.
        v.insert("volume_size".into(), "1".into());
        v.insert("source_id".into(), "rhel".into());
        hook("source_id", &mut v, &s);
        assert_eq!(v["volume_size"], "50");

        // No new volume: the flavor leaves the size alone, until the volume is turned on.
        v.insert("create_volume".into(), "false".into());
        v.insert("volume_size".into(), "20".into());
        v.insert("source_id".into(), "debian".into());
        pick(&mut v, "big");
        assert_eq!(v["volume_size"], "20");
        v.insert("create_volume".into(), "true".into());
        hook("create_volume", &mut v, &s);
        assert_eq!(v["volume_size"], "50");
    }

    #[test]
    fn launch_ends_with_a_metadata_step_whose_pairs_are_checked() {
        let d = launch_dialog(Lang::EnUs);
        let last = d.steps.last().unwrap();
        assert_eq!((last.title.as_str(), last.required), ("Metadata", false));
        let f = d.fields.iter().find(|f| f.name == "metadata").unwrap();
        assert_eq!(f.catalog, Some("OS::Nova::Server"));
        let base = [
            ("name", "web"),
            ("source_id", "img"),
            ("flavor", "f"),
            ("networks", "n1"),
        ];
        let with = |pairs: &'static str| {
            let mut v = base.to_vec();
            v.push(("metadata", pairs));
            vals(&v)
        };
        let OsAction::ServerLaunch(s) = (d.build)(&with(r#"[["role"," web "]]"#)).unwrap() else {
            panic!()
        };
        assert_eq!(s.metadata, [("role".to_string(), "web".to_string())]);
        assert!((d.build)(&with(r#"[["","web"]]"#)).is_err(), "a row needs a key");
        let check = d.check.clone().unwrap();
        let mut v = launch_values();
        v.insert("metadata".into(), r#"[["a","1"],["a","2"]]"#.into());
        assert!(check(&v, &sets()).iter().any(|(f, _)| *f == "metadata"));
        assert_eq!(
            metadata_problem(Lang::EsEs, &[("".into(), "x".into())]).as_deref(),
            Some("Cada entrada necesita una clave.")
        );
        assert!(metadata_problem(Lang::EnUs, &[("a".into(), "1".into())]).is_none());
    }

    #[test]
    fn launch_checks_volume_size_flavor_and_networks() {
        let d = launch_dialog(Lang::EnUs);
        let (check, block, s) = (d.check.clone().unwrap(), d.block.clone().unwrap(), sets());
        let mut v = launch_values();
        v.insert("source_id".into(), "rhel".into());
        v.insert("volume_size".into(), "10".into());
        v.insert("networks".into(), String::new());
        let p = check(&v, &s);
        assert!(
            p.iter()
                .any(|(f, m)| *f == "volume_size" && m.contains("at least 20 GB"))
        );
        assert!(p.iter().any(|(f, _)| *f == "networks"));

        let small = &s[&ChoiceSet::Flavors][0];
        let reason = block("flavor", small, &v, &s).unwrap();
        assert!(reason.contains("2048 MB of RAM"), "{reason}");
        assert_eq!(block("flavor", &s[&ChoiceSet::Flavors][1], &v, &s), None);
        // Booting straight from the image also needs the root disk.
        v.insert("create_volume".into(), "false".into());
        v.insert("source_id".into(), "debian".into());
        assert_eq!(
            block("flavor", small, &v, &s),
            None,
            "debian needs 1 GB and no RAM minimum"
        );
        v.insert("ports".into(), "p1".into());
        assert!(check(&v, &s).iter().all(|(f, _)| *f != "networks"), "a port is enough");
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;
    use crate::components::dialog::Kind;

    #[test]
    fn upload_formats_are_the_configured_ones_cinder_supports() {
        let def = crate::prefs::ImagePrefs::default().disk_formats;
        assert_eq!(upload_formats(&def), ["raw", "qcow2", "vmdk", "vdi", "vhd", "ploop"]);
        assert_eq!(upload_formats(&["qcow2".into(), "iso".into()]), ["qcow2"]);
        assert_eq!(upload_formats(&["iso".into()]), ["raw"], "nothing usable: raw");
    }

    #[test]
    fn launch_wizard_follows_the_launch_settings() {
        let field = |d: &Dialog, n: &str| d.fields.iter().find(|f| f.name == n).cloned();
        let sources = |d: &Dialog| match field(d, "source").map(|f| f.kind) {
            Some(Kind::Select(Source::Static(o))) => o.into_iter().map(|(v, _)| v).collect::<Vec<_>>(),
            _ => vec![],
        };
        let def = launch_with(Lang::EnUs, &crate::prefs::LaunchPrefs::default(), None);
        assert_eq!(sources(&def).len(), 4);
        assert_eq!(
            field(&def, "create_volume").unwrap().default,
            "true",
            "default: boot from a new volume"
        );
        assert!(!field(&def, "key_name").unwrap().required && field(&def, "admin_pass").is_none());

        let p = crate::prefs::LaunchPrefs {
            disable_image: true,
            disable_instance_snapshot: true,
            create_volume: false,
            config_drive: true,
            requires_keypair: true,
            can_set_password: true,
            ..Default::default()
        };
        let d = launch_with(Lang::EnUs, &p, None);
        assert_eq!(sources(&d), ["volume", "volume_snapshot"]);
        assert_eq!(field(&d, "source").unwrap().default, "volume", "first offered source");
        assert_eq!(
            (
                field(&d, "create_volume").unwrap().default.as_str(),
                field(&d, "config_drive").unwrap().default.as_str()
            ),
            ("false", "true")
        );
        assert!(field(&d, "key_name").unwrap().required);
        assert!(matches!(field(&d, "admin_pass").unwrap().kind, Kind::Password));
        let from_image = launch_with(Lang::EnUs, &p, Some("image"));
        assert_eq!(
            sources(&from_image),
            ["image", "volume", "volume_snapshot"],
            "a row's own source stays"
        );
        assert!(!field(&def, "create_volume").unwrap().fixed, "users choose by default");
    }

    #[test]
    fn hide_create_volume_fixes_the_configured_choice() {
        for create_volume in [true, false] {
            let p = crate::prefs::LaunchPrefs {
                create_volume,
                hide_create_volume: true,
                ..Default::default()
            };
            let d = launch_with(Lang::EnUs, &p, None);
            let f = d.fields.iter().find(|f| f.name == "create_volume").unwrap();
            assert!(f.fixed, "never rendered");
            // What the dialog submits when the user can't touch the field: its default.
            let v = vals(&[
                ("name", "web"),
                ("source", "image"),
                ("source_id", "img"),
                ("create_volume", f.default.as_str()),
                ("volume_size", "30"),
                ("flavor", "f"),
                ("networks", "n1"),
            ]);
            let shows = |n: &str| (d.fields.iter().find(|f| f.name == n).unwrap().show_if.unwrap())(&v.0);
            assert_eq!(
                shows("volume_size"),
                create_volume,
                "Volume Size only with a new volume"
            );
            assert_eq!(shows("delete_on_terminate"), create_volume);
            let OsAction::ServerLaunch(s) = (d.build)(&v).unwrap() else {
                panic!()
            };
            assert_eq!(s.create_volume, create_volume, "the configured choice is sent");
            assert_eq!(s.volume_size_gb, create_volume.then_some(30));
        }
    }

    #[test]
    fn launch_short_fields_are_narrowed() {
        let d = launch_dialog(Lang::EnUs);
        let width = |n: &str| d.fields.iter().find(|f| f.name == n).unwrap().width;
        let look = |n: &str| d.fields.iter().find(|f| f.name == n).unwrap().look.clone();
        assert_eq!(look("count"), Some(Look::Counter { max: 100 }));
        assert_eq!(look("create_volume"), Some(Look::Switch));
        assert_eq!(look("delete_on_terminate"), Some(Look::Switch));
        assert_eq!(look("config_drive"), Some(Look::Switch));
        assert_eq!(look("az"), Some(Look::Radios(RadioStyle::Zones)));
        assert!(matches!(look("source"), Some(Look::Radios(RadioStyle::Cards(n))) if n.len() == 4));
        assert_eq!(look("disk_partition"), Some(Look::Radios(RadioStyle::Chips)));
        assert_eq!(width("name"), Some(FieldWidth::L));
        assert_eq!(width("description"), Some(FieldWidth::L));
        assert_eq!(width("volume_size"), Some(FieldWidth::Xs));
        assert_eq!(width("user_data"), Some(FieldWidth::Xl));
        // Every pick of the wizard is one list; only the flavors have filter chips.
        for pick in [
            "source_id",
            "flavor",
            "networks",
            "ports",
            "security_groups",
            "key_name",
            "server_group",
        ] {
            let want_chips = pick == "flavor";
            assert!(
                matches!(look(pick), Some(Look::List { families }) if families.is_some() == want_chips),
                "{pick}"
            );
        }
        // Tables keep the whole pane.
        for table in ["source_id", "flavor", "networks", "key_name"] {
            assert_eq!(width(table), None, "{table}");
        }
    }

    #[test]
    fn launch_form_builds_a_launch_spec() {
        let d = launch_dialog(Lang::EnUs);
        let a = (d.build)(&vals(&[
            ("name", "web"),
            ("count", "2"),
            ("source", "image"),
            ("source_id", "img"),
            ("create_volume", "true"),
            ("volume_size", "30"),
            ("flavor", "f"),
            ("networks", "n1,n2"),
            ("security_groups", "default"),
        ]))
        .unwrap();
        let OsAction::ServerLaunch(s) = a else { panic!() };
        assert_eq!((s.count, s.volume_size_gb, s.network_ids.len()), (2, Some(30), 2));
        assert!(s.create_volume);
        // missing flavor is reported
        assert!((d.build)(&vals(&[("name", "x"), ("source_id", "i")])).is_err());
    }

    #[test]
    fn console_and_log_shortcuts_follow_what_the_tabs_accept() {
        let menu = |status: &str, console: bool| {
            let ops = allowed(status, Some(false), false);
            let inst = instance(status, false);
            let mut items: Vec<MenuItem> = ops.iter().map(|op| instance_item(Lang::EnUs, &inst, *op)).collect();
            insert_view_links(&mut items, &ops, Lang::EnUs, &inst, console);
            items
        };
        let links = |items: &[MenuItem]| {
            items
                .iter()
                .filter_map(|m| match &m.kind {
                    crate::components::dialog::ItemKind::Link(href) => Some((m.label.clone(), href.clone())),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let active = menu("ACTIVE", true);
        assert_eq!(
            links(&active),
            [
                ("Console".to_string(), "/project/instances/i?tab=console".to_string()),
                ("View Log".to_string(), "/project/instances/i?tab=log".to_string()),
            ]
        );
        let at = active.iter().position(|m| m.label == "Console").unwrap();
        assert_eq!(active[at - 1].label, "Edit Port Security Groups", "Horizon's place");
        assert_eq!(links(&menu("SHUTOFF", true)).len(), 1, "no console unless ACTIVE");
        assert!(links(&menu("ACTIVE", false)).is_empty(), "[console] off");
        assert!(links(&menu("SOFT_DELETED", true)).is_empty());
    }

    #[test]
    fn edit_security_groups_sends_the_difference_and_needs_ports() {
        let mut inst = instance("ACTIVE", false);
        let has = |inst: &Instance| {
            instance_items(Lang::EnUs, inst)
                .iter()
                .any(|m| m.label == "Edit Security Groups")
        };
        assert!(!has(&inst), "no ports: Nova would answer 400");
        inst.addresses = vec![Address {
            network: "net".into(),
            addr: "10.0.0.5".into(),
            floating: false,
            mac: None,
        }];
        assert!(has(&inst));
        assert!(!allowed("SHELVED_OFFLOADED", Some(false), false).contains(&Op::EditSecurityGroups));
        let d = security_groups_dialog(Lang::EnUs, "i", &inst.security_groups);
        assert_eq!(
            (d.build)(&vals(&[("groups", "web,ssh")])).unwrap(),
            OsAction::ServerSetSecurityGroups {
                id: "i".into(),
                add: vec!["web".into(), "ssh".into()],
                remove: vec!["default".into()]
            }
        );
        assert!((d.build)(&vals(&[("groups", "default")])).is_err(), "nothing changed");
    }

    #[test]
    fn security_group_editors_are_filtered_tables_next_to_each_other() {
        use crate::components::dialog::Kind;
        let ops = allowed("ACTIVE", Some(false), false);
        let at = |op| ops.iter().position(|o| *o == op).unwrap();
        assert_eq!(
            at(Op::EditPortSecurityGroups),
            at(Op::EditSecurityGroups) + 1,
            "the two items sit together"
        );
        assert!(
            allowed("SHELVED_OFFLOADED", Some(false), false).contains(&Op::EditPortSecurityGroups),
            "per port stays available"
        );
        for d in [
            security_groups_dialog(Lang::EnUs, "i", &[]),
            port_security_groups_dialog(Lang::EnUs, "i"),
        ] {
            let f = d.fields.iter().find(|f| f.name == "groups").unwrap();
            assert!(
                matches!(f.kind, Kind::Pick { multi: true, .. }),
                "{}: Allocated / Available with a filter",
                d.title
            );
        }
    }

    #[test]
    fn resize_rejects_the_current_flavor_and_launch_presets_the_source() {
        let items = instance_items(Lang::EnUs, &instance("ACTIVE", false));
        let resize = items.iter().find(|m| m.label == "Resize Instance").unwrap();
        let crate::components::dialog::ItemKind::Dialog(open) = &resize.kind else {
            panic!()
        };
        let d = open();
        assert!((d.build)(&vals(&[("flavor", "f1")])).is_err());
        assert!(matches!(
            (d.build)(&vals(&[("flavor", "f2")])),
            Ok(OsAction::ServerResize { .. })
        ));
        let d = launch_from(Lang::EnUs, "volume", "v1");
        let get = |n: &str| d.fields.iter().find(|f| f.name == n).unwrap().default.clone();
        assert_eq!(
            (get("source"), get("source_id")),
            ("volume".to_string(), "v1".to_string())
        );
    }

    #[test]
    fn edit_resize_and_rebuild_send_only_what_changed() {
        let mut inst = instance("ACTIVE", false);
        inst.description = Some("old".into());
        inst.manual_disk_partition = Some(true);
        let built = |label: &str, values: &[(&str, &str)]| {
            let items = instance_items(Lang::EnUs, &inst);
            let item = items.iter().find(|m| m.label == label).unwrap();
            let crate::components::dialog::ItemKind::Dialog(open) = &item.kind else {
                panic!()
            };
            (open().build)(&vals(values)).unwrap()
        };
        let rename = |description| built("Edit Instance", &[("name", "n"), ("description", description)]);
        assert!(matches!(
            rename("old"),
            OsAction::ServerUpdate { description: None, .. }
        ));
        assert!(matches!(rename(""), OsAction::ServerUpdate { description: Some(d), .. } if d.is_empty()));
        let resize = |disk| built("Resize Instance", &[("flavor", "f2"), ("disk_partition", disk)]);
        assert!(matches!(
            resize("manual"),
            OsAction::ServerResize {
                manual_disk_partition: None,
                ..
            }
        ));
        assert!(matches!(
            resize("auto"),
            OsAction::ServerResize {
                manual_disk_partition: Some(false),
                ..
            }
        ));
        let rebuild = built(
            "Rebuild Instance",
            &[("image", "i1"), ("description", "new"), ("disk_partition", "manual")],
        );
        assert_eq!(
            rebuild,
            OsAction::ServerRebuild {
                id: "i".into(),
                image_id: "i1".into(),
                description: Some("new".into()),
                manual_disk_partition: None,
            }
        );
    }

    #[test]
    fn associate_ip_to_a_known_port_has_no_port_field() {
        let d = associate_ip_to_port_dialog(Lang::EnUs, "vip");
        assert!(d.fields.iter().all(|f| f.name != "port"), "the port is fixed");
        assert_eq!(
            (d.build)(&vals(&[("allocate", "false"), ("ip", "f1")])).unwrap(),
            OsAction::FloatingIpAssociate {
                id: "f1".into(),
                port_id: "vip".into()
            }
        );
        assert_eq!(
            (d.build)(&vals(&[("allocate", "true"), ("pool", "ext")])).unwrap(),
            OsAction::FloatingIpAllocate {
                network_id: "ext".into(),
                description: None,
                port_id: Some("vip".into()),
                qos_policy_id: None,
                dns_domain: None,
                dns_name: None
            }
        );
        assert!((d.build)(&vals(&[("allocate", "true")])).is_err(), "a pool is needed");
    }

    #[test]
    fn associate_ip_picks_an_existing_ip_or_allocates_one() {
        let d = associate_ip_dialog(Lang::EnUs, "s1");
        let port = d.fields.iter().find(|f| f.name == "port").unwrap();
        assert!(port.searchable, "search box however few ports");
        let a = (d.build)(&vals(&[("allocate", "false"), ("ip", "f1"), ("port", "p1")])).unwrap();
        assert_eq!(
            a,
            OsAction::FloatingIpAssociate {
                id: "f1".into(),
                port_id: "p1".into()
            }
        );
        let a = (d.build)(&vals(&[("allocate", "true"), ("pool", "ext"), ("port", "p1")])).unwrap();
        assert_eq!(
            a,
            OsAction::FloatingIpAllocate {
                network_id: "ext".into(),
                description: None,
                port_id: Some("p1".into()),
                qos_policy_id: None,
                dns_domain: None,
                dns_name: None
            }
        );
    }

    #[test]
    fn instance_menu_depends_on_state() {
        let labels = |status, locked| -> Vec<String> {
            instance_items(Lang::EnUs, &instance(status, locked))
                .into_iter()
                .map(|m| m.label)
                .collect()
        };
        let active = labels("ACTIVE", false);
        assert!(active.contains(&"Shut Off Instance".into()));
        assert!(active.contains(&"Lock Instance".into()));
        assert!(!active.contains(&"Start Instance".into()));
        let off = labels("SHUTOFF", true);
        assert!(off.contains(&"Start Instance".into()));
        assert!(off.contains(&"Unlock Instance".into()));
        assert!(!off.contains(&"Soft Reboot Instance".into()));
        assert_eq!(active.last().unwrap(), "Delete Instance", "delete is always last");
    }

    #[test]
    fn zone_selectors_offer_any_zone() {
        let d = launch_from(Lang::EnUs, "image", "img");
        let az = d.fields.iter().find(|f| f.name == "az").unwrap();
        assert_eq!(az.empty_label.as_deref(), Some("Any Availability Zone"));
    }
}
