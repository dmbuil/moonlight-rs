# Changelog

All notable changes to Moonlight, newest first. Every commit bumps the patch number; 0.4.0 is the
first version considered fit for real use, so nothing earlier is listed. The numbers in brackets
are `ROADMAP.md` items; the version is shown at the bottom of the user menu.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [1.0.47] - 2026-12-29

### Fixed

- The build passes the lints of Rust 1.101.

## [1.0.46] - 2026-12-29

### Changed

- Menus, dropdown lists and the date and time pickers drop into place when they open and fade out
  when they close.

## [1.0.45] - 2026-12-29

### Added

- *Edit Volume* has an *Enable Secure Boot* switch for a bootable, available volume: it sets the
  image properties that make Nova boot it with UEFI and Secure Boot [185].

### Changed

- In dialogs, a field that appears or disappears fades while it opens or closes, so what is below
  slides instead of jumping [183].

## [1.0.44] - 2026-12-18

### Added

- Admin: unhealthy-service counters on the Hypervisors and System Information tabs [174]; global
  search by ID, IP, MAC or name that jumps to the resource [175]; *Stuck resources*, instances,
  volumes and snapshots in a transient state for too long [177]; the instances of a host one click
  away, and host names as links [179].
- *Drain Host* in the Compute Host row menu: disables the service, then migrates the ticked
  instances; the tab gets an *Instances* column with a *Drained* pill at zero [178].
- *Capacity* tab (beta) on Hypervisors: how many more instances of each flavor fit now, from
  Placement's free vCPU and RAM per host (disk is never counted) [181].
- *Unused Resources* under System: volumes, floating IPs, ports, snapshots, security groups and
  networks nothing seems to use, with 7/30/90-day idle chips and the usual bulk delete [176].

### Changed

- The top bar's search is an expandable bubble opened by the magnifier, with a smooth animation;
  on phones it grows across the whole bar.

## [1.0.42] - 2026-12-14

### Added

- *Console* and *View Log* in the instance menus, in Project and Admin, with `[console] enabled`.
  The instance page's tab is now in the URL (`?tab=log`), so it can be linked to [169].
- Security group rows expand to show their rules, in *Launch Instance*, the port dialogs, *Edit
  Security Groups* and *Edit Port Security Groups* [171].

### Changed

- Overview hour totals above 99,999,999 read as powers of ten (`4.9594 × 10⁸`), the totals keeping
  the full number in a tooltip [168].
- The *Log Length* of an instance's *Log* tab is a counter with − and + buttons; an emptied field
  now means 1 line rather than `[console] log_length` [170].

## [1.0.41] - 2026-12-14

### Changed

- `FEATURES.md`: *Log lines per instance* and the topology popover's *Open Console* are left out by
  design, no longer counted as gaps.

## [1.0.40] - 2026-12-14

### Fixed

- `FEATURES.md`: the Network and total rows of the score table counted one item too many.

## [1.0.39] - 2026-12-14

### Added

- *Description* in *Edit Instance* and *Rebuild Instance*, *Disk Partition* in *Resize* and
  *Rebuild Instance*, *Bootable* in *Edit Volume* and *MTU* (admins only) in *Create Network* [164].
- *DNS Domain* and *DNS Name* in *Allocate IP To Project*, with the new `dns` plugin [164].

### Changed

- The DNS names and domains of floating IPs show only with `dns` in `[plugins] enabled`, Designate
  in the catalog and Neutron's `dns-integration`. Add `dns` to keep seeing them [164].

### Fixed

- Section pages: cards show at once with a placeholder for each count, instead of waiting for
  every count, and no longer move when a count arrives.

## [1.0.38] - 2026-12-13

### Added

- Volume snapshot detail: the snapshot's metadata and Cinder's messages about it [167].

## [1.0.37] - 2026-12-13

### Added

- Admin *Compute Host*: *Evacuate Host* for a host that is down and *Migrate Host* for a disabled
  one [153].

### Changed

- *New Host* has a search box in the migration dialogs.

## [1.0.36] - 2026-12-13

### Changed

- Table rows: icon buttons for the main action and *Edit*, and a menu that lists every action,
  instead of the split button [166].

## [1.0.35] - 2026-12-13

### Changed

- *Power State* of instances and *Admin State* of networks and routers show as pills [165].

## [1.0.34] - 2026-12-13

### Added

- Admin network page: *Used IPs* and *Free IPs* per subnet, and a *DHCP Agents* tab to add or
  remove agents [154].

## [1.0.33] - 2026-12-13

### Changed

- `FEATURES.md`: languages and per-user page size are discarded by design; scores recounted.

## [1.0.32] - 2026-12-13

### Added

- *Edit Subnet* changes the gateway (or disables it), the allocation pools and the host routes
  [161].
- *Add Rule*: Horizon's rule templates (SSH, HTTP, All TCP and so on) and any other IP protocol by
  number or name [162].
- *Launch Instance*: *Create Key Pair* and *Import Public Key* inside the *Key Pair* step; the new
  key comes back selected [163].
- `FEATURES.md`: parity with Horizon, control by control.

## [1.0.26] - 2026-12-09

### Changed

- `serde`, `serde_core` and `serde_derive` 1.0.230: 1.0.229 was yanked from crates.io.

## [1.0.25] - 2026-12-08

### Added

- Load balancers: traffic statistics on *Overview* and a *Status Tree* tab with the status of each
  listener, pool, health monitor and member [155].
- *Failover Load Balancer* for admins. Load balancers of the OVN provider get neither it nor the
  statistics [155].

## [1.0.24] - 2026-12-08

### Added

- *Cancel Transfer* on a volume still awaiting its transfer: the offer is withdrawn and the volume
  is *available* again. The volume page shows the pending transfer's name and ID [151].

## [1.0.23] - 2026-12-08

### Changed

- Key Manager requests are built by the OpenStack SDK (`openstack-sdk-key-manager` 0.1.0).
  Nothing changes on screen, except that request previews show `/secrets` where they showed
  `/v1/secrets` [150].
- Moonlight now runs version discovery on the Key Manager: a `GET` on Barbican's endpoint when
  it connects, which must answer with its version document [150].

### Security

- The SDK's copies of a Key Manager request body, an order's passphrase included, are not wiped
  from memory, as Moonlight's own were [150].

## [1.0.22] - 2026-12-08

### Security

- `ssh-key` 0.7, which generates new key pairs: `rsa` (GHSA-c38w-74pg-36hr, listed in
  `Cargo.lock` but never compiled) is gone, and `curve25519-dalek` is 5.1 (RUSTSEC-2026-0620).
- `chrono` (RUSTSEC-2026-0543, unmaintained) is out of the dependency tree, with
  `openstack-sdk-auth-oidcaccesstoken` 0.22.9. 1.0.21 left it in by mistake [149].
- Load tests: `serde_json` 1.0.157 (RUSTSEC-2026-0649, -0650 and -0659).

## [1.0.21] - 2026-12-08

### Changed

- OpenStack SDK 0.24 (from 0.22.8). Nothing changes on screen, and sessions survive the upgrade
  [149].
- A `[tls] ca_file` without a usable certificate now makes connections to the cloud fail, instead
  of being ignored; with `verify = false` it is only logged [149].
- Dates and times use `jiff`, as the SDK does, instead of the unmaintained `chrono` [149].

## [1.0.20] - 2026-12-08

### Changed

- `AGENTS.md`: every commit that bumps the version adds its `CHANGELOG.md` entry.
- `CHANGELOG.md` is complete again, with 1.0.7 and 1.0.9 to 1.0.19.

## [1.0.19] - 2026-12-08

### Changed

- *Create Flavor*, *Edit Flavor* and *Create Host Aggregate* are laid out like *Launch Instance*;
  projects and hosts are one searchable list, also in *Modify Access* and *Manage Hosts*. The
  flavor ID starts empty instead of `auto`, and a line over the projects of *Create* / *Edit
  Flavor* says whether the flavor will be public or private [148].
- Compute hosts to pick from are marked when disabled or down [148].

## [1.0.18] - 2026-12-08

### Changed

- *Create Image* starts on *File* when uploads are enabled; before, on *URL* when the cloud
  allowed it.

### Fixed

- *Upload to Image* offers the `public` visibility to admins only. A `public` default falls back
  to `private` for everyone else.

## [1.0.17] - 2026-12-08

### Changed

- *Create Firewall Group* is laid out like *Launch Instance*, in three steps. *Policies* has a
  diagram of which way ingress and egress go, and an example under each [148].

## [1.0.16] - 2026-12-07

### Security

- `serde_json` 1.0.157 (RUSTSEC-2026-0649, RUSTSEC-2026-0650).

## [1.0.15] - 2026-12-07

### Fixed

- On phones the list pager wraps instead of making the page, and any open dialog, wider than the
  screen.

## [1.0.14] - 2026-12-07

### Fixed

- *Availability Zone Hints* in *Create Network* no longer fails on clouds that answer 400 to the
  filtered zone list [148].

## [1.0.13] - 2026-12-07

### Changed

- *Create Image* is laid out like *Launch Instance*, in three steps: *Image Details*, *Source and
  Settings* and *Metadata* [148].

## [1.0.12] - 2026-12-07

### Changed

- *Create Port* and *Edit Port* are laid out like *Launch Instance*; security groups are one
  searchable list [148].

## [1.0.11] - 2026-12-06

### Changed

- *Create Network* and *Create Subnet* are laid out like *Launch Instance*. *Create Subnet* from
  a network's subnets is now the same two-step wizard [148].

## [1.0.10] - 2026-12-06

### Changed

- *Create Load Balancer* is laid out like *Launch Instance* [148].

## [1.0.9] - 2026-12-05

### Added

- *Launch Instance* has a *Metadata* step [147].
- Flavors can be filtered by VCPUs, and by the families set in `[launch] flavor_families` (empty
  by default) [147].

### Changed

- *Launch Instance* is redesigned: fields sized to their content, a counter, switches, zone
  chips, boot source cards and floating labels. Picks are one searchable list instead of two
  tables, and ordered picks are chips that can be dragged or moved with the arrow keys [147].
- Every wizard's stepper is evenly spaced; on phones, long wizards show *Step n of N* with a
  progress bar [147].

## [1.0.8] - 2026-12-04

### Changed

- Connections to the cloud now prefer the post-quantum hybrid key exchange `X25519MLKEM768`
  (rustls 0.23.48), and P-384 ahead of X25519 and P-256 among the classical groups. Before, a
  server that accepted both could settle on `X25519`.

### Added

- `CONFIGURATION.md`: post-quantum TLS, with how to create and check an ML-DSA certificate.

## [1.0.7] - 2026-12-03

### Fixed

- Deleting a resource from its own detail page goes back to the list instead of staying on *This
  resource does not exist, or it was deleted* [146].

## [1.0.6] - 2026-12-03

### Changed

- `AGENTS.md`: `main` is protected, so every change goes on its own branch and through a pull
  request.

## [1.0.5] - 2026-12-03

### Fixed

- Test messages no longer print whole actions, which code scanning reported as cleartext
  logging of secrets (test code only) [145].

## [1.0.4] - 2026-12-03

### Added

- `[plugins] admin_managed` (`MOONLIGHT_PLUGINS_ADMIN_MANAGED`; `qos` and `trunk`): only admins
  get the *Network QoS* and *Trunks* panels and their writes, while everyone still picks a QoS
  policy for a router gateway or a floating IP. It limits what Moonlight offers, not Neutron's
  API. *System Information* marks the plugins managed by admins [145].

### Fixed

- Section page counts are refused for every plugin panel whose plugin is not enabled, not only
  for *Trunks*, *Load Balancers* and Key Manager's [145].

## [1.0.3] - 2026-12-03

### Added

- Admin section pages count Hypervisors, Host Aggregates, Volume Types, Storage Pools, Group
  Types, RBAC Policies and Metadata Definitions on their cards [143].

### Changed

- The favicon is the Telefónica mark, and the user menu's icon is Mística's filled user account
  [143].
- *Create Application Credential* follows Mística: calendar and clock buttons inside their
  fields, *Now* as an icon chip, the access rule examples as code blocks in the (i), and a red
  *Unrestricted* check. *Expiration Date* and *Expiration Time* each have their own tip. The
  picker, *Now* and tip changes also reach Key Manager's dialogs [144].
- Section page headers keep one size when switching sections; *Projects* and *Users* have new
  icons, and the project menu shows the folder one [143].
- The README describes the new look [143].

### Fixed

- The (i) cards stay inside the window, scrolling when it is shorter than they are [144].
- One-step dialogs: an overlay scrollbar no longer covers the right edge of the fields [144].
- Below 900px the closed menu no longer leaves a faint shadow on the left edge [143].

### Security

- Dependencies updated. Two advisories without a usable fix are ignored in `deny.toml`, to be
  revisited: RUSTSEC-2026-0543 (`chrono` is unmaintained) and RUSTSEC-2026-0620
  (`curve25519-dalek` 4.x, affected only in nightly Rust builds).

## [1.0.2] - 2026-12-02

### Fixed

- Dark theme: the jobs tray's progress track is visible again, and a job's stop message is in
  the danger colour [143].
- Phone width: tab bars stay on one scrolling row, header buttons and dialog footers wrap (the
  wizard's *Cancel* was off screen), long titles break and are smaller, and the closed menu
  casts less of a shadow [143].
- *Firewall* tabs mark only the selected one as the current page [143].
- Closing a dialog on a later wizard step no longer throws an error [143].
- Browsers revalidate the WASM, JS and CSS bundles after a deploy instead of keeping old ones
  [143].

## [1.0.1] - 2026-12-02

### Changed

- The sidebar has a *Management* section (*Identity*, with its own section page, *API Access*
  and *Quotas*), and *Project* / *Admin* chips at the bottom [143].
- Collapsed, a click on a group goes to its page without expanding the sidebar; expanded, one
  group is open at a time [143].
- Project › Overview shows *Limit Summary* and *Usage Summary* as two tabs, and every tab bar
  follows Mística's tabs [143].

### Fixed

- Link buttons, such as *Download CSV Summary*, look like secondary buttons again [143].

## [1.0.0] - 2026-12-02

### Added

- Section pages: a sidebar group opens a page with a card per panel, with its icon, a
  description and a count of what the project owns [143].

### Changed

- Mística icons throughout, Mística's selected look in the sidebar, and a dark theme aligned to
  Mística with AA contrast [143].
- Column titles lose the entity prefix (*Name*, *Image*, *Type*), and the Compute section is
  *Cómputo* in Spanish [143].
- A destructive first row action with a menu is red on both halves [143].

### Fixed

- Checkboxes in forms keep their fill while focused [143].

## [0.4.20] - 2026-12-01

### Changed

- New look: Mística, Telefónica's design system, with the Telefonica Sans font and a Cloud
  Portal layout. A blue top bar and a sidebar (collapsible; a drawer below 900px) replace the
  old menu bars, controls follow Mística, and wizards show its stepper [143].

### Fixed

- *Show deleted* hid, for non-admins, the live instances not changed within its window [124].

## [0.4.19] - 2026-12-01

### Added

- `[websso] strict_origin` (default `false`) refuses a `null` or missing `Origin` on the WebSSO
  callback; successful WebSSO sign-ins log the origin [102].

### Security

- WebSSO login CSRF: the federated *Sign In* now starts with a same-origin POST [102].

## [0.4.18] - 2026-11-26

### Added

- *Associate* / *Disassociate Floating IP* on load balancers, picking a free IP or allocating
  one from a pool; the list shows the VIP's floating IP, and Network › Floating IPs can
  associate with VIP ports [139].
- *Create Port* gains device ID and owner, MAC address, subnet, VNIC type, port security and
  security groups [140].
- Bulk delete of a network's ports [141].
- Bulk delete on every tab of a load balancer's detail, retrying while Octavia is still busy
  [142].

## [0.4.17] - 2026-11-25

Roadmap changes only.

## [0.4.16] - 2026-11-24

### Added

- *Add Interface* to a router takes an optional IP address, so a second router can use the same
  subnet [138].
- Bulk *Delete Interfaces* on a router and *Delete Subnets* on a network [136, 137].

### Fixed

- Launching an instance with a server group sent the group in a form Nova rejects. Not yet
  confirmed with a real launch [135].

## [0.4.15] - 2026-11-23

### Added

- *CLI equivalent* for many more actions: instance lifecycle, volume attachments, floating IPs,
  security groups, key pairs, server groups, snapshots, deletes, routers, ports and load
  balancers [129].

### Changed

- Images list rows keep one height with or without metadata pills, and the instances lists put
  the *from volume* tag under the image name [133, 134].

### Fixed

- Snapshots of volume-backed instances were listed as plain images [132].

## [0.4.14] - 2026-11-20

Roadmap changes only.

## [0.4.13] - 2026-11-18

### Added

- *CLI equivalent* for deleting instances, networks, routers and volumes, and for creating
  volumes [129].

## [0.4.12] - 2026-11-18

### Added

- `[ui] show_cli` (default `false`): the result dialog shows the `openstack` commands for an
  instance, network or router creation [129].
- A router's detail shows the QoS policy of its external gateway [127].

### Fixed

- *Create Subnet*: ticking *Disable Gateway* hides *Gateway IP*, whose value was left in the
  field [126].

## [0.4.11] - 2026-11-18

### Added

- `[images] pills`: chosen image properties show as pills in Compute › Images and in the
  *Launch Instance* source step, whose filter matches them; hovering an image name in the list
  shows its description [130].

## [0.4.10] - 2026-11-16

Repository housekeeping only (`.git-blame-ignore-revs`).

## [0.4.9] - 2026-11-16

### Changed

- The login page reveals the password with an eye icon [125].

## [0.4.8] - 2026-11-16

Code formatting only.

## [0.4.7] - 2026-11-16

### Added

- A *Show deleted* toggle on Project and Admin › Instances; `[ui] deleted_instances_days` sets
  how far back non-admins see [124].

## [0.4.6] - 2026-11-16

### Added

- `[launch] hide_create_volume` removes *Create New Volume* from *Launch Instance* [123].

## [0.4.5] - 2026-11-15

### Added

- Contextual help in dialogs, adapted from Horizon's wizard step panels, modal descriptions and
  field help, in English and Spanish [122]:
  - *Launch Instance*: an (i) on every field but name and description: zone, count, boot source
    (ephemeral versus persistent storage), *Create New Volume*, volume size, delete on instance
    delete, flavor, networks, ports, security groups, key pair (with an `ssh-keygen` example),
    customization script, disk partition, configuration drive and server group. Clearer help
    lines on the Source, Flavor and Security Groups steps.
  - Tips in Create/Edit Image, Upload to Image, Create Volume, trunks (parent port, subports
    with the `ip link … type vlan` example, segmentation type), Create User, Change Password,
    Create Flavor, admin Create Network, subnet fields, Edit Port, host aggregates and volume
    groups.
  - An intro line on 17 one-step dialogs: Allocate IP, Create Security Group, Add Rule, Change
    Volume Type, volume transfers, backups, instance Create Snapshot, volume types, QoS specs,
    group types, volume type encryption and Import Public Key, among others.

### Changed

- Long field footnotes are now one short sentence (at most 90 characters, 105 in Spanish); the
  rest moved into the field's (i), extended for complex fields such as Key Manager secrets and
  orders, application credential access rules, metadata prefixes, the image URL, security group
  rules, host routes, listener certificates and pool members. Footnotes that warn about a
  consequence (the key pair download, *Unrestricted*, *Delete Volumes*, *Reset Status*, …) stay
  visible [122].
- A few Spanish texts that used *tú* now use *usted*, like the rest of the interface.

### Fixed

- Checkbox fields never showed their (i). It now sits beside the label, and clicking it doesn't
  tick the box.

## [0.4.4] - 2026-11-15

### Added

- Load tests: `loadtest/`, a separate crate with a fake OpenStack and Goose scenarios (sign in,
  Overview, Instances, instance detail, Volumes, Networks), and criterion benchmarks on the
  mappers (`benches/mapping.rs`). `README.md` has a Performance section with the first results
  against the fake cloud [120].

### Changed

- The *Your session has expired* dialog offers only *Sign In*; ×, Escape and the backdrop also go
  to the login page. The error page for an expired session drops *Back to safety* the same way
  [121].

## [0.4.3] - 2026-11-15

### Added

- *Create Image* from a file uploads in the background: the dialog closes once the image record
  exists and the jobs tray shows the transfer (progress, speed, time left, *Cancel upload*). A
  failed or cancelled upload keeps its reason and offers *Delete Image*; the browser asks before
  closing a tab that is still sending, and the Images list shows an *Uploading N%* pill [45].
- Admin › Volume › Storage Pools: every Cinder pool with its capacities, over-subscription, thin
  or thick provisioning and volume and snapshot counts, a Storage Summary of charts, and a detail
  page with the vendor capabilities [119].

### Changed

- *Launch Instance*: choosing a flavor raises *Volume Size* to its root disk when *Create New
  Volume* is on, never lowering it [118].

## [0.4.2] - 2026-11-14

### Added

- Admin › Networks: a Network Type column and filter; the network detail shows the type,
  physical network and segmentation ID to admins [115].

### Changed

- QoS Policy selects show the policy ID, greyed, after names that occur more than once, and
  the filter matches it too [116].
- Dialogs ease their height when a wizard's content grows or shrinks (not under reduced motion)
  [117].

## [0.4.1] - 2026-11-14

### Changed

- Every module, function, type and constant has a doc comment; rustdoc builds clean in both
  targets and CI checks it [97].

## [0.4.0] - 2026-11-14

### Added

- `[ui] quota_edit = all / admin / off` decides who sees *Edit Quotas* on the session's own
  project, enforced on the server [112].
- The login page shows a background image (light and dark, crossfading with the theme), and its
  card eases to its new height when switching between Keystone credentials and a federated
  choice [114].
- The user menu ends with the Moonlight version.

### Changed

- The firewall quotas use the Firewall panel's labels instead of the raw keys [113].

[0.4.5]: https://github.com/dmbuil/moonlight-rs/compare/9c657ca...6324242
[0.4.4]: https://github.com/dmbuil/moonlight-rs/compare/918cd5a...9c657ca
[0.4.3]: https://github.com/dmbuil/moonlight-rs/compare/fab682e...918cd5a
[0.4.2]: https://github.com/dmbuil/moonlight-rs/compare/500a163...fab682e
[0.4.1]: https://github.com/dmbuil/moonlight-rs/compare/8da1dc2...500a163
[0.4.0]: https://github.com/dmbuil/moonlight-rs/commit/8da1dc2
