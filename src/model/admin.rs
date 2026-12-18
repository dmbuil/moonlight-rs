//! The Admin dashboard: system info, hypervisors, providers, flavors, volume types, RBAC.

use super::*;

// ---------------------------------------------------------------------------
// Admin dashboard
// ---------------------------------------------------------------------------

/// Admin › System › System Information: Horizon's four tabs. Each list that
/// failed keeps the others, as Project › Quotas does.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SystemInfo {
    /// *Services*: the token's catalog, every region.
    pub services: Vec<CatalogService>,
    /// *Compute Services* (Nova `os-services`); `None` without Nova in the catalog.
    pub compute: Option<Fallible<HostService>>,
    /// *Block Storage Services* (Cinder `os-services`); `None` without Cinder.
    pub volume: Option<Fallible<HostService>>,
    /// *Network Agents* (Neutron `agents`); `None` without Neutron or its
    /// `agent` extension.
    pub agents: Option<Fallible<NetworkAgent>>,
}

impl SystemInfo {
    /// Unhealthy services per tab (roadmap 174): compute, block storage, network agents.
    pub fn unhealthy(&self) -> [u32; 3] {
        let hosts = |f: &Option<Fallible<HostService>>| {
            f.as_ref()
                .map_or(0, |f| f.rows.iter().filter(|s| s.unhealthy()).count() as u32)
        };
        [
            hosts(&self.compute),
            hosts(&self.volume),
            self.agents
                .as_ref()
                .map_or(0, |f| f.rows.iter().filter(|a| a.unhealthy()).count() as u32),
        ]
    }
}

/// A list that may have failed on its own: `error` set, `rows` empty.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fallible<T> {
    pub rows: Vec<T>,
    pub error: Option<String>,
}

impl<T> From<Result<Vec<T>, AppError>> for Fallible<T> {
    fn from(r: Result<Vec<T>, AppError>) -> Self {
        match r {
            Ok(rows) => Fallible { rows, error: None },
            Err(e) => Fallible {
                rows: vec![],
                error: Some(e.to_string()),
            },
        }
    }
}

/// One catalog service in one region, with each of its endpoints.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CatalogService {
    pub name: String,
    pub service_type: String,
    /// `-` when the endpoints name no region.
    pub region: String,
    /// `(interface, url)`, sorted by interface (`admin`, `internal`, `public`).
    pub endpoints: Vec<(String, String)>,
}

/// A Nova or Cinder `os-services` entry.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HostService {
    /// Nova's service ID: a UUID from compute 2.53 (Admin's list asks for it),
    /// the target of *Enable* / *Disable Service*. Empty when Nova sent none.
    #[serde(default)]
    pub id: String,
    pub binary: String,
    pub host: String,
    pub zone: Option<String>,
    /// `status` is `enabled` (an operator can disable a service).
    pub enabled: bool,
    /// `state` is `up` (the service reports in).
    pub up: bool,
    /// Last report, RFC 3339 UTC; `None` when never reported.
    pub updated_at: Option<String>,
    pub disabled_reason: Option<String>,
    /// Nova's `forced_down`: an operator or fencing marked the host down (Nova only).
    #[serde(default)]
    pub forced_down: bool,
}

impl HostService {
    /// Unhealthy (roadmap 174): enabled yet down, never reported, or forced down. A disabled
    /// service that is down is how an operator takes a host out for maintenance.
    pub fn unhealthy(&self) -> bool {
        self.enabled && (!self.up || self.forced_down || self.updated_at.is_none())
    }
}

/// A Neutron agent (`GET /v2.0/agents`, extension `agent`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NetworkAgent {
    /// The agent's ID, for *Add* / *Remove DHCP Agent*.
    pub id: String,
    pub agent_type: String,
    pub binary: String,
    pub host: String,
    pub zone: Option<String>,
    pub admin_up: bool,
    pub alive: bool,
    /// Last heartbeat, RFC 3339 UTC.
    pub heartbeat: Option<String>,
}

impl NetworkAgent {
    /// Unhealthy (roadmap 174): administratively up but not alive.
    pub fn unhealthy(&self) -> bool {
        self.admin_up && !self.alive
    }
}

/// A Glance metadata definitions namespace (Admin › System › Metadata
/// Definitions): the vocabularies offered by *Update Metadata* dialogs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MetadefNamespace {
    /// The namespace's ID (`OS::Compute::Watchdog`).
    pub namespace: String,
    /// `display_name`, else the namespace.
    pub name: String,
    pub description: Option<String>,
    /// Resource types it applies to (`OS::Nova::Flavor`, `OS::Glance::Image`…).
    pub resource_types: Vec<String>,
    /// `visibility` is `public`.
    pub public: bool,
    pub protected: bool,
    /// The associations that have a `prefix` (`OS::Nova::Flavor` → `hw:`), for
    /// *Update Associations*.
    #[serde(default)]
    pub prefixes: Vec<(String, String)>,
}

/// Admin › Metadata Definitions › a namespace: Glance's
/// `GET metadefs/namespaces/{namespace}`, shown as Horizon's *Overview* and
/// *Contents* tabs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MetadefNamespaceDetail {
    /// The list's fields (for the row menu, too).
    pub namespace: MetadefNamespace,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub associations: Vec<MetadefAssociation>,
    /// The namespace's own properties, by name.
    pub properties: Vec<MetadefProperty>,
    /// Its objects, by name.
    pub objects: Vec<MetadefObject>,
    /// The whole definition, pretty-printed (Horizon's *Contents* shows it).
    pub raw: String,
}

/// A resource type a namespace applies to, with how its properties are named there.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MetadefAssociation {
    pub name: String,
    /// Put before each property's name on that resource type (`hw:`).
    pub prefix: Option<String>,
    /// Where on the resource they go (`image`, `scheduler_hints`…).
    pub properties_target: Option<String>,
}

/// A metadef property: the key a resource can carry and what its value may be.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MetadefProperty {
    pub name: String,
    pub title: Option<String>,
    /// JSON-schema `type` (`string`, `integer`, `boolean`, `array`…).
    pub kind: String,
    pub description: Option<String>,
    /// The default, as text (JSON for a non-string).
    pub default: Option<String>,
    /// `enum` (or an array's `items.enum`), as text.
    pub allowed: Vec<String>,
}

/// A metadef object: a named group of properties.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MetadefObject {
    pub name: String,
    pub description: Option<String>,
    /// Its properties' names, sorted.
    pub properties: Vec<String>,
}

/// How a catalog property is typed (Glance metadef `type`): picks the value input of the
/// *Update Metadata* picker. Arrays and objects fall back to `Text`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MetadataKind {
    Text,
    Integer,
    Number,
    Boolean,
}

/// One property a Glance metadata definitions namespace offers for a resource type
/// (`OS::Glance::Image`, `OS::Nova::Server`, `OS::Cinder::Volume`, `OS::Cinder::Snapshot`):
/// a suggestion in *Update Metadata*, as Horizon's *Available Metadata* column.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MetadataOption {
    /// The key to store: the property name with the association's `prefix` applied
    /// (`hw:` + `cpu_policy`).
    pub key: String,
    /// `title`, else the property name.
    pub title: String,
    pub description: Option<String>,
    pub kind: MetadataKind,
    /// Allowed values (`enum`), as text; empty = free input.
    pub choices: Vec<String>,
    /// `default`, as text.
    pub default: Option<String>,
    /// The namespace's display name, to group the suggestions.
    pub namespace: String,
}

/// Prefix of the image properties Glance manages itself (`os_glance_failed_import`, …).
pub const GLANCE_PROPERTY_PREFIX: &str = "os_glance_";

/// Whether the image metadata editors hide this key and the server refuses to write it:
/// Glance's own `os_glance_*`, or one of `[images] reserved_properties`.
pub fn is_reserved_image_key(key: &str, reserved: &[String]) -> bool {
    key.starts_with(GLANCE_PROPERTY_PREFIX) || reserved.iter().any(|r| r == key)
}

/// The resource types whose metadata the catalog can suggest for (the only values
/// `list_metadata_options` accepts): the ones Moonlight has a key/value editor for.
pub const METADATA_RESOURCE_TYPES: [&str; 6] = [
    "OS::Glance::Image",
    "OS::Nova::Server",
    "OS::Cinder::Volume",
    "OS::Cinder::Snapshot",
    "OS::Nova::Flavor",
    "OS::Nova::Aggregate",
];

/// A row of an Admin list of every project's resources: the Project panel's
/// row plus Horizon's *Project* and, where it has one, *Host* column.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Owned<T> {
    /// The owner's name, else its ID; `-` when the API doesn't say.
    pub project: String,
    /// Nova's `OS-EXT-SRV-ATTR:host`, Cinder's `os-vol-host-attr:host`.
    pub host: Option<String>,
    /// The owner's ID (admin *Associate* offers that project's ports).
    #[serde(default)]
    pub project_id: Option<String>,
    /// When the API last changed the row (Nova `updated`, Cinder `updated_at`), RFC 3339 UTC.
    #[serde(default)]
    pub updated: Option<String>,
    pub row: T,
}

/// The Nova server statuses *Stuck Resources* looks for (roadmap 177): building, changing or failed.
pub const STUCK_SERVER_STATUSES: &[&str] = &[
    "BUILD",
    "REBUILD",
    "REBOOT",
    "HARD_REBOOT",
    "RESIZE",
    "REVERT_RESIZE",
    "MIGRATING",
    "ERROR",
];
/// The Cinder volume statuses that are transient or failed.
pub const STUCK_VOLUME_STATUSES: &[&str] = &[
    "creating",
    "deleting",
    "attaching",
    "detaching",
    "extending",
    "retyping",
    "error",
    "error_deleting",
    "error_extending",
    "error_restoring",
];
/// The Cinder snapshot statuses that are transient or failed.
pub const STUCK_SNAPSHOT_STATUSES: &[&str] = &["creating", "deleting", "error", "error_deleting"];
/// Most rows read per status (a cloud with more has bigger problems than this page).
pub const STUCK_LIMIT: u32 = 200;
/// The thresholds *Stuck Resources* offers, in minutes.
pub const STUCK_MINUTES: [i64; 4] = [15, 60, 360, 1440];

/// Admin › System › Stuck Resources: every row in a transient or failed status, with when it last
/// changed; the page keeps those older than the chosen threshold ([`stuck_for`]).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stuck {
    pub instances: Fallible<Owned<Instance>>,
    pub volumes: Fallible<Owned<Volume>>,
    pub snapshots: Fallible<Owned<Snapshot>>,
}

/// Seconds a row has been as it is, if `updated` (RFC 3339) is at least `minutes` old at `now`
/// (Unix seconds). A row without a readable time is kept, with no age: better shown than lost.
pub fn stuck_for(updated: Option<&str>, now: i64, minutes: i64) -> Option<Option<i64>> {
    let Some(t) = updated.and_then(|u| u.parse::<jiff::Timestamp>().ok()) else {
        return Some(None);
    };
    let age = now - t.as_second();
    (age >= minutes * 60).then_some(Some(age))
}

/// One flavor of Admin › Hypervisors › *Capacity*: how many more instances of it fit now.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CapacityRow {
    pub id: String,
    pub name: String,
    pub vcpus: i64,
    pub ram_mb: i64,
    /// Root plus ephemeral disk, GiB (what Placement is asked for as `DISK_GB`).
    pub disk_gb: i64,
    /// Instances that still fit, summed over the hosts; `None` when Placement refused the query.
    pub fits: Option<i64>,
    /// Hosts that take at least one.
    pub hosts: Option<i64>,
    /// The flavor has extra specs Placement's plain query does not weigh (traits, NUMA, PCI…): the
    /// number is an upper bound.
    pub estimate: bool,
}

/// What Placement is asked for to host one instance of a flavor: `VCPU` and `MEMORY_MB` only. The
/// disk is left out on purpose: the tab counts compute capacity (a flavor's disk is often not what
/// the instance uses, as with boot from volume), so it never limits the number.
pub fn flavor_need(vcpus: i64, ram_mb: i64) -> Vec<(&'static str, i64)> {
    vec![("VCPU", vcpus), ("MEMORY_MB", ram_mb)]
}

/// Whether a flavor's extra specs steer the scheduler in ways the capacity query ignores:
/// Placement `resources:` and `trait:`, NUMA, huge pages, CPU pinning, PCI and aggregate matching.
pub fn specs_not_counted(extra_specs: &[(String, String)]) -> bool {
    extra_specs.iter().any(|(k, _)| {
        [
            "resources",
            "trait",
            "hw",
            "pci_passthrough",
            "aggregate_instance_extra_specs",
        ]
        .iter()
        .any(|p| k.split([':', '_']).next() == Some(p) || k.starts_with(&format!("{p}:")))
    })
}

/// The idle times *Unused Resources* offers, in days (the page's default is the second).
pub const UNUSED_DAYS: [i64; 3] = [7, 30, 90];

/// One candidate of *Unused Resources*: what it is, whose it is, and when it last changed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UnusedRow {
    pub id: String,
    /// The name, else the ID.
    pub name: String,
    /// The owner's name, else its ID; `-` when unknown.
    pub project: String,
    /// What helps judge it: the size, the address, the network…
    pub detail: String,
    /// When the API last changed it (`updated_at`), RFC 3339 UTC; the page's idle time compares
    /// with it, since a volume detached long ago has an old one.
    pub updated: Option<String>,
}

/// Admin › System › Unused Resources: what nothing seems to use, one list per kind. A list that
/// failed, or was too long to read whole, carries its message and no rows (a partial read would
/// call used things unused).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Unused {
    pub volumes: Fallible<UnusedRow>,
    pub floating_ips: Fallible<UnusedRow>,
    pub ports: Fallible<UnusedRow>,
    pub snapshots: Fallible<UnusedRow>,
    pub security_groups: Fallible<UnusedRow>,
    pub networks: Fallible<UnusedRow>,
}

/// What an Admin search text looks like (roadmap 175): each kind runs only the calls that can
/// match it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchInput {
    /// A UUID, with dashes.
    Id(String),
    /// An IPv4 or IPv6 address, as written.
    Ip(String),
    /// A MAC address, lower case with colons.
    Mac(String),
    /// Anything else: part of a name.
    Text(String),
}

/// Longest search text accepted.
pub const MAX_SEARCH: usize = 100;

/// Tells what `q` is: a UUID (with or without dashes), an IP, a MAC (`:` or `-`) or a name.
/// `None` when it is empty, too long or has control characters.
pub fn classify_search(q: &str) -> Option<SearchInput> {
    let q = q.trim();
    if q.is_empty() || q.chars().count() > MAX_SEARCH || q.chars().any(char::is_control) {
        return None;
    }
    let hex = |s: &str| s.chars().all(|c| c.is_ascii_hexdigit());
    if q.len() == 36 && q.matches('-').count() == 4 && hex(&q.replace('-', "")) {
        return Some(SearchInput::Id(q.to_ascii_lowercase()));
    }
    if q.len() == 32 && hex(q) {
        let q = q.to_ascii_lowercase();
        return Some(SearchInput::Id(format!(
            "{}-{}-{}-{}-{}",
            &q[..8],
            &q[8..12],
            &q[12..16],
            &q[16..20],
            &q[20..]
        )));
    }
    if q.parse::<std::net::IpAddr>().is_ok() {
        return Some(SearchInput::Ip(q.to_string()));
    }
    let mac: Vec<&str> = q.split([':', '-']).collect();
    if mac.len() == 6 && mac.iter().all(|b| b.len() == 2 && hex(b)) {
        return Some(SearchInput::Mac(mac.join(":").to_ascii_lowercase()));
    }
    Some(SearchInput::Text(q.to_string()))
}

/// The kind of resource a search hit is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SearchKind {
    Instance,
    Volume,
    Snapshot,
    Image,
    Network,
    Port,
    Router,
    FloatingIp,
}

/// One search result: what it is, where it lives, and the page that shows it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SearchHit {
    pub kind: SearchKind,
    pub id: String,
    pub name: String,
    /// The owner's name, else its ID; `-` when unknown.
    pub project: String,
    /// What helps tell it from others: the status, the addresses…
    pub detail: String,
    pub href: String,
}

/// Admin search results; a kind whose call failed leaves its message in `errors`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchResults {
    pub hits: Vec<SearchHit>,
    pub errors: Vec<String>,
}

/// Most hits read per kind.
pub const SEARCH_LIMIT: u32 = 25;

/// Admin › Compute › Hypervisors: the hypervisors and Horizon's *Compute Host*
/// tab (the `nova-compute` services).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hypervisors {
    pub hypervisors: Vec<HypervisorRow>,
    pub hosts: Fallible<HostService>,
    /// Whether the catalog has Placement: the *Resource Provider* tab, loaded
    /// only when opened (`get_admin_resource_providers`; two calls per provider).
    #[serde(default)]
    pub placement: bool,
}

impl Hypervisors {
    /// Unhealthy hypervisors and compute hosts (roadmap 174), for the tabs' counters.
    pub fn unhealthy(&self) -> (u32, u32) {
        (
            self.hypervisors.iter().filter(|h| h.unhealthy()).count() as u32,
            self.hosts.rows.iter().filter(|s| s.unhealthy()).count() as u32,
        )
    }

    /// Horizon's *Hypervisor Summary*: VCPUs, RAM (MiB) and local disk (GiB),
    /// `(used, total)` summed over every hypervisor.
    pub fn totals(&self) -> [(i64, i64); 3] {
        let sum = |f: fn(&HypervisorRow) -> (i64, i64)| {
            self.hypervisors
                .iter()
                .map(f)
                .fold((0, 0), |(u, t), (a, b)| (u + a, t + b))
        };
        [
            sum(|h| (h.vcpus_used, h.vcpus)),
            sum(|h| (h.ram_used_mb, h.ram_mb)),
            sum(|h| (h.disk_used_gb, h.disk_gb)),
        ]
    }
}

/// Admin › Volume › Storage Pools: every Cinder backend pool
/// (`scheduler-stats/get_pools?detail=true`) with its volume and snapshot counts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoragePools {
    pub pools: Vec<StoragePoolRow>,
}

impl StoragePools {
    /// Whether any pool reports `provisioned_capacity_gb` as a number: some
    /// drivers (NetApp's) leave it to the scheduler, and a donut of zeros would
    /// read as nothing provisioned.
    pub fn reports_provisioned(&self) -> bool {
        self.pools
            .iter()
            .any(|p| matches!(p.provisioned, Some(Capacity::Gb(_))))
    }

    /// The *Storage Summary* donuts, `(value, total capacity)` in GB summed over
    /// the pools whose total is a number: used (total minus free), allocated and
    /// provisioned. A pool whose free, allocated or provisioned capacity is not a
    /// number counts 0 for that one.
    pub fn totals(&self) -> [(i64, i64); 3] {
        let gb = |c: &Option<Capacity>| match c {
            Some(Capacity::Gb(v)) => *v,
            _ => 0.0,
        };
        let (mut used, mut allocated, mut provisioned, mut total) = (0.0, 0.0, 0.0, 0.0);
        for p in &self.pools {
            let Some(Capacity::Gb(t)) = p.total else { continue };
            total += t;
            if let Some(Capacity::Gb(f)) = p.free {
                used += (t - f).max(0.0);
            }
            allocated += gb(&p.allocated);
            provisioned += gb(&p.provisioned);
        }
        let r = |v: f64| v.round() as i64;
        [
            (r(used), r(total)),
            (r(allocated), r(total)),
            (r(provisioned), r(total)),
        ]
    }
}

/// A capacity a Cinder driver reports: GB, or one of the two words the
/// scheduler accepts instead of a number.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Capacity {
    Gb(f64),
    /// `"infinite"`: a backend without a fixed size (some NFS or cloud drivers).
    Infinite,
    /// `"unknown"`: the driver could not tell.
    Unknown,
}

/// One Cinder pool (`host@backend#pool`) and its capabilities. Options are
/// `None` when the driver doesn't report that capability.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoragePoolRow {
    /// `host@backend#pool`, what a volume's `os-vol-host-attr:host` names.
    pub name: String,
    /// `volume_backend_name`, what volume types select with their extra spec.
    pub backend: Option<String>,
    pub protocol: Option<String>,
    pub vendor: Option<String>,
    pub driver_version: Option<String>,
    pub total: Option<Capacity>,
    pub free: Option<Capacity>,
    pub allocated: Option<Capacity>,
    pub provisioned: Option<Capacity>,
    pub reserved_percentage: Option<f64>,
    /// `max_over_subscription_ratio` as reported: a number or `auto`.
    pub over_subscription: Option<String>,
    pub thin: Option<bool>,
    pub thick: Option<bool>,
    pub multiattach: Option<bool>,
    /// When the driver last reported its stats (RFC 3339, UTC).
    pub updated: Option<String>,
    /// Volumes whose `os-vol-host-attr:host` is this pool, every project's.
    pub volumes: usize,
    /// Snapshots of those volumes.
    pub snapshots: usize,
    /// Every other capability the driver reports, sorted by key; nested
    /// objects and lists as compact JSON.
    pub extra: Vec<(String, String)>,
}

/// One resource class of a Placement provider: its usage and inventory.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProviderResource {
    pub used: i64,
    pub reserved: i64,
    pub total: i64,
    /// Overcommit factor (`16.0` for VCPUs by default): what can be allocated
    /// is `(total - reserved) × allocation_ratio`.
    pub allocation_ratio: f64,
}

/// A Placement resource provider (compute node, or a nested one such as a
/// GPU or a NUMA cell), with Horizon's VCPU, RAM and disk figures.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ResourceProviderRow {
    pub uuid: String,
    pub name: String,
    /// `None` when the provider has no inventory of that class (nested ones).
    pub vcpus: Option<ProviderResource>,
    pub memory_mb: Option<ProviderResource>,
    pub disk_gb: Option<ProviderResource>,
    /// `parent_provider_uuid` (Placement 1.14); `None` for a compute node.
    #[serde(default)]
    pub parent: Option<String>,
    /// 0 for a compute node, 1 for its children (a GPU device)…: set by
    /// [`provider_tree`], which also shortens the children's names.
    #[serde(default)]
    pub depth: u8,
    /// The compute node's UUID (its own for a node): the tab collapses a host's
    /// rows by it. Set by [`provider_tree`].
    #[serde(default)]
    pub host: String,
    /// How many providers sit under this one (all levels): a host's toggle
    /// shows it. Set by [`provider_tree`].
    #[serde(default)]
    pub descendants: usize,
    /// `VGPU` (one unit per vGPU the physical GPU can host). On a compute node
    /// with GPUs, the sum of its children's.
    #[serde(default)]
    pub vgpus: Option<ProviderResource>,
    /// Every other class (PCI devices, `CUSTOM_*`…), by name.
    #[serde(default)]
    pub others: Vec<(String, ProviderResource)>,
    /// The provider's `CUSTOM_*` traits (on a GPU, how operators and Nova name
    /// its vGPU type, e.g. `CUSTOM_NVIDIA_468`); asked only for GPU providers.
    #[serde(default)]
    pub custom_traits: Vec<String>,
}

/// The tab's rows as a tree: each compute node (no parent) by name, then its
/// descendants under it, children named without their host's prefix
/// (`cmp-0_pci_0000_84_00_0` → `pci 0000:84:00.0`, Nova's naming). A node with
/// GPUs gets the sum of their `VGPU` as its own. Orphans (parent not listed) stay
/// at the top level.
pub fn provider_tree(rows: Vec<ResourceProviderRow>) -> Vec<ResourceProviderRow> {
    let known: std::collections::HashSet<String> = rows.iter().map(|r| r.uuid.clone()).collect();
    let (mut roots, children): (Vec<_>, Vec<_>) = rows
        .into_iter()
        .partition(|r| r.parent.as_ref().is_none_or(|p| !known.contains(p)));
    roots.sort_by_key(|r| r.name.to_lowercase());
    let mut out = Vec::new();
    /// Pushes `node` then its children, depth first; `host` is the compute node's (UUID, name)
    /// that each descendant records and loses from its name.
    fn add(
        node: ResourceProviderRow,
        depth: u8,
        host: (&str, &str),
        children: &[ResourceProviderRow],
        out: &mut Vec<ResourceProviderRow>,
    ) {
        let mut kids: Vec<ResourceProviderRow> = children
            .iter()
            .filter(|c| c.parent.as_deref() == Some(node.uuid.as_str()))
            .cloned()
            .collect();
        kids.sort_by_key(|c| c.name.to_lowercase());
        let (host_uuid, host_name) = if depth == 0 {
            (node.uuid.clone(), node.name.clone())
        } else {
            (host.0.to_string(), host.1.to_string())
        };
        let mut node = node;
        node.depth = depth;
        node.host = host_uuid.clone();
        if depth > 0 {
            node.name = short_provider_name(&host_name, &node.name);
        }
        if node.vgpus.is_none() && !kids.is_empty() {
            node.vgpus = sum_resources(kids.iter().filter_map(|k| k.vgpus.as_ref()));
        }
        let at = out.len();
        out.push(node);
        for k in kids {
            add(k, depth.saturating_add(1), (&host_uuid, &host_name), children, out);
        }
        out[at].descendants = out.len() - at - 1;
        // A collapsed host still says which vGPU types it has: its devices' traits.
        if out[at].custom_traits.is_empty() {
            let mut types: Vec<String> = out[at + 1..].iter().flat_map(|d| d.custom_traits.clone()).collect();
            types.sort();
            types.dedup();
            out[at].custom_traits = types;
        }
    }
    for r in roots {
        add(r, 0, ("", ""), &children, &mut out);
    }
    out
}

/// `cmp-0_pci_0000_84_00_0` under `cmp-0` → `pci 0000:84:00.0`; other names
/// lose only the host prefix.
pub(super) fn short_provider_name(host: &str, name: &str) -> String {
    let rest = name
        .strip_prefix(host)
        .and_then(|r| r.strip_prefix('_'))
        .unwrap_or(name);
    match rest.strip_prefix("pci_") {
        Some(addr) => {
            let p: Vec<&str> = addr.split('_').collect();
            match p.as_slice() {
                [domain, bus, slot, func] => format!("pci {domain}:{bus}:{slot}.{func}"),
                _ => rest.to_string(),
            }
        }
        None => rest.to_string(),
    }
}

/// Used, reserved and total summed (allocation ratio of the first); `None` when empty.
fn sum_resources<'a>(rs: impl Iterator<Item = &'a ProviderResource>) -> Option<ProviderResource> {
    rs.fold(None, |acc: Option<ProviderResource>, r| {
        Some(match acc {
            None => r.clone(),
            Some(a) => ProviderResource {
                used: a.used + r.used,
                reserved: a.reserved + r.reserved,
                total: a.total + r.total,
                allocation_ratio: a.allocation_ratio,
            },
        })
    })
}

/// The tab's vGPU summary over [`provider_tree`]'s rows: `(in use, total, GPUs,
/// hosts)`. A GPU is a provider holding `VGPU` itself, not a host's sum of its
/// children (older Nova puts `VGPU` on the compute node, which then counts as one).
pub fn vgpu_summary(rows: &[ResourceProviderRow]) -> (i64, i64, usize, usize) {
    let (mut used, mut total, mut gpus, mut hosts) = (0, 0, 0, 0);
    for (i, r) in rows.iter().enumerate() {
        let Some(v) = &r.vgpus else { continue };
        if r.depth == 0 {
            hosts += 1;
        }
        let summed = rows[i + 1..]
            .iter()
            .take_while(|c| c.depth > r.depth)
            .any(|c| c.vgpus.is_some());
        if !summed {
            gpus += 1;
            used += v.used;
            total += v.total;
        }
    }
    (used, total, gpus, hosts)
}

/// One hypervisor (compute 2.53: usage fields are gone from 2.88).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HypervisorRow {
    pub id: String,
    pub hostname: String,
    /// `hypervisor_type` (`QEMU`, `ironic`…).
    pub kind: String,
    pub vcpus_used: i64,
    pub vcpus: i64,
    pub ram_used_mb: i64,
    pub ram_mb: i64,
    pub disk_used_gb: i64,
    pub disk_gb: i64,
    /// `running_vms`.
    pub instances: i64,
    pub up: bool,
    pub enabled: bool,
}

impl HypervisorRow {
    /// Unhealthy (roadmap 174): enabled yet down.
    pub fn unhealthy(&self) -> bool {
        self.enabled && !self.up
    }
}

/// Admin › Compute › Host Aggregates, with Horizon's *Availability Zones* table.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Aggregates {
    pub aggregates: Vec<AggregateRow>,
    pub zones: Fallible<ZoneRow>,
}

/// One host aggregate (`os-aggregates`): its hosts and metadata.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AggregateRow {
    pub id: String,
    pub name: String,
    pub zone: Option<String>,
    pub hosts: Vec<String>,
    /// Sorted by key; `availability_zone` included, as Horizon shows it.
    pub metadata: Vec<(String, String)>,
}

/// A compute availability zone (`os-availability-zone/detail`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ZoneRow {
    pub name: String,
    pub hosts: Vec<String>,
    pub available: bool,
}

/// Admin › Compute › Flavors: public and private flavors.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FlavorRow {
    pub id: String,
    pub name: String,
    pub vcpus: i64,
    pub ram_mb: i64,
    pub disk_gb: i64,
    pub ephemeral_gb: i64,
    /// MB; Nova sends `""` for none.
    pub swap_mb: i64,
    pub rxtx_factor: Option<f64>,
    pub public: bool,
    /// Extra specs, sorted by key (Horizon's *Metadata* column says whether
    /// there are any).
    pub extra_specs: Vec<(String, String)>,
    /// Projects allowed to use a private flavor (`os-flavor-access`): `(ID,
    /// name)`, the ID as name when Keystone doesn't name it, sorted by name.
    /// Empty for public flavors, and when the access list could not be read.
    #[serde(default)]
    pub access: Vec<(String, String)>,
}

/// Admin › Volume › Volume Types, with Horizon's *QoS Specs* table.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VolumeTypes {
    pub types: Vec<VolumeTypeRow>,
    pub qos: Fallible<QosSpecRow>,
}

/// One Cinder volume type (`types`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VolumeTypeRow {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    /// The associated QoS spec (`qos_specs_id`), named when the list has it.
    pub qos: Option<Ref>,
    /// Has an encryption spec (`types/{id}/encryption` is not empty).
    pub encrypted: bool,
    pub public: bool,
    pub extra_specs: Vec<(String, String)>,
    /// The encryption spec, when `encrypted` (prefills *Update Encryption*).
    #[serde(default)]
    pub encryption: Option<EncryptionSpec>,
}

/// A volume type's encryption (`types/{id}/encryption`), Horizon's form.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EncryptionSpec {
    /// The encryptor: `luks`, `plain`, or a class path
    /// (`nova.volume.encryptors.luks.LuksEncryptor`).
    pub provider: String,
    /// `front-end` (Nova encrypts) or `back-end` (the storage does).
    pub control_location: String,
    /// e.g. `aes-xts-plain64`; `None`: the provider's default.
    pub cipher: Option<String>,
    /// Bits; `None`: the provider's default.
    pub key_size: Option<u32>,
}

/// One Cinder QoS spec (`qos-specs`), its key/value specs sorted by key.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct QosSpecRow {
    pub id: String,
    pub name: String,
    /// `front-end`, `back-end` or `both`.
    pub consumer: String,
    pub specs: Vec<(String, String)>,
}

/// Admin › Volume › Group Types.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GroupTypeRow {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub public: bool,
    /// `group_specs` (e.g. `consistent_group_snapshot_enabled`).
    #[serde(default)]
    pub specs: Vec<(String, String)>,
}

/// Admin › Network › RBAC Policies.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RbacPolicyRow {
    pub id: String,
    /// The policy's owner, named.
    pub project: String,
    /// `network`, `qos_policy`, `security_group`, `address_scope`…
    pub object_type: String,
    /// The object, named when the list knows it (networks, QoS policies,
    /// security groups), else its ID.
    pub object: Ref,
    /// The project it is shared with, named; `*` for every project.
    pub target: String,
    /// The target's ID (`*` for every project): *Edit Policy* preselects it.
    #[serde(default)]
    pub target_id: String,
    /// `access_as_shared` or `access_as_external`.
    pub action: String,
}

/// A catalog endpoint for *API Access* (empty `url`: no endpoint in this region).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ApiEndpoint {
    pub service_type: String,
    pub name: Option<String>,
    pub url: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_text_is_told_apart() {
        let id = "6f1b2c3d-0a1b-4c5d-8e9f-001122334455";
        assert_eq!(classify_search(id), Some(SearchInput::Id(id.into())));
        assert_eq!(
            classify_search(" 6F1B2C3D0A1B4C5D8E9F001122334455 "),
            Some(SearchInput::Id(id.into())),
            "no dashes, upper case, spaces"
        );
        assert_eq!(classify_search("10.0.0.7"), Some(SearchInput::Ip("10.0.0.7".into())));
        assert_eq!(classify_search("fe80::1"), Some(SearchInput::Ip("fe80::1".into())));
        assert_eq!(
            classify_search("FA-16-3E-00-11-22"),
            Some(SearchInput::Mac("fa:16:3e:00:11:22".into()))
        );
        assert_eq!(classify_search("web-01"), Some(SearchInput::Text("web-01".into())));
        assert_eq!(
            classify_search("10.0.0"),
            Some(SearchInput::Text("10.0.0".into())),
            "a partial address is a name"
        );
        assert_eq!(classify_search("   "), None);
        assert_eq!(classify_search("a\nb"), None);
        assert_eq!(classify_search(&"x".repeat(MAX_SEARCH + 1)), None);
    }

    #[test]
    fn stuck_for_keeps_rows_at_least_as_old_as_the_threshold() {
        let now = "2026-12-18T12:00:00Z".parse::<jiff::Timestamp>().unwrap().as_second();
        assert_eq!(stuck_for(Some("2026-12-18T11:00:00Z"), now, 60), Some(Some(3600)));
        assert_eq!(stuck_for(Some("2026-12-18T11:00:01Z"), now, 60), None);
        assert_eq!(stuck_for(None, now, 60), Some(None), "unknown time: shown, no age");
        assert_eq!(stuck_for(Some("garbage"), now, 60), Some(None));
    }

    fn service(enabled: bool, up: bool) -> HostService {
        HostService {
            id: "u".into(),
            binary: "nova-compute".into(),
            host: "c1".into(),
            zone: None,
            enabled,
            up,
            updated_at: Some("2026-12-18T10:00:00Z".into()),
            disabled_reason: None,
            forced_down: false,
        }
    }

    #[test]
    fn a_service_is_unhealthy_when_enabled_and_down() {
        assert!(service(true, false).unhealthy());
        assert!(!service(true, true).unhealthy());
        assert!(!service(false, false).unhealthy(), "disabled for maintenance");
        let never = HostService {
            updated_at: None,
            ..service(true, true)
        };
        assert!(never.unhealthy(), "never reported");
        let forced = HostService {
            forced_down: true,
            ..service(true, true)
        };
        assert!(forced.unhealthy(), "forced down");
        let disabled_forced = HostService {
            forced_down: true,
            ..service(false, true)
        };
        assert!(!disabled_forced.unhealthy());
    }

    #[test]
    fn agents_and_hypervisors_follow_the_same_rule() {
        let agent = |admin_up, alive| NetworkAgent {
            id: "a".into(),
            agent_type: "DHCP agent".into(),
            binary: "neutron-dhcp-agent".into(),
            host: "n1".into(),
            zone: None,
            admin_up,
            alive,
            heartbeat: None,
        };
        assert_eq!(
            [(true, false), (true, true), (false, false)].map(|(a, l)| agent(a, l).unhealthy()),
            [true, false, false]
        );
        let hv = |enabled, up| HypervisorRow {
            id: "h".into(),
            hostname: "c1".into(),
            kind: "QEMU".into(),
            vcpus_used: 0,
            vcpus: 0,
            ram_used_mb: 0,
            ram_mb: 0,
            disk_used_gb: 0,
            disk_gb: 0,
            instances: 0,
            up,
            enabled,
        };
        let h = Hypervisors {
            hypervisors: vec![hv(true, false), hv(true, true), hv(false, false)],
            hosts: Fallible {
                rows: vec![service(true, false), service(true, false), service(true, true)],
                error: None,
            },
            placement: false,
        };
        assert_eq!(h.unhealthy(), (1, 2));
        let info = SystemInfo {
            services: vec![],
            compute: Some(h.hosts.clone()),
            volume: None,
            agents: Some(Fallible {
                rows: vec![agent(true, false)],
                error: None,
            }),
        };
        assert_eq!(info.unhealthy(), [2, 0, 1]);
    }

    /// A pool with only the capacities set.
    fn pool(total: Option<Capacity>, free: Option<Capacity>, allocated: f64, provisioned: f64) -> StoragePoolRow {
        StoragePoolRow {
            name: String::new(),
            backend: None,
            protocol: None,
            vendor: None,
            driver_version: None,
            total,
            free,
            allocated: Some(Capacity::Gb(allocated)),
            provisioned: Some(Capacity::Gb(provisioned)),
            reserved_percentage: None,
            over_subscription: None,
            thin: None,
            thick: None,
            multiattach: None,
            updated: None,
            volumes: 0,
            snapshots: 0,
            extra: Vec::new(),
        }
    }

    #[test]
    fn storage_totals_skip_pools_without_a_numeric_total() {
        let gb = |v| Some(Capacity::Gb(v));
        let pools = StoragePools {
            pools: vec![
                pool(gb(1000.0), gb(400.0), 500.0, 1500.0),
                pool(gb(200.4), Some(Capacity::Unknown), 10.0, 20.0),
                pool(Some(Capacity::Infinite), gb(5.0), 99.0, 99.0),
                pool(None, None, 7.0, 7.0),
            ],
        };
        assert_eq!(
            pools.totals(),
            [(600, 1200), (510, 1200), (1520, 1200)],
            "infinite or missing totals left out; unknown free counts no usage"
        );
        assert!(pools.reports_provisioned());
        let mut none = pool(gb(10.0), gb(5.0), 0.0, 0.0);
        none.provisioned = None;
        assert!(
            !StoragePools { pools: vec![none] }.reports_provisioned(),
            "no driver reports it: no donut"
        );
    }
}

/// The network page's *DHCP Agents* tab: the DHCP agents hosting the network and the rest, which
/// *Add DHCP Agent* offers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NetworkDhcpAgents {
    pub hosting: Vec<NetworkAgent>,
    pub others: Vec<NetworkAgent>,
}
