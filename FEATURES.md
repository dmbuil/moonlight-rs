# Features: parity with Horizon

What Moonlight does compared with Horizon, control by control. Analysed on 2026-12-13 with
Moonlight 1.0.31 against the Horizon of a test cloud.

## How to use this file

- **Before adding a roadmap item or building a feature,** find its row here. A 🟡 or ❌ row
  says what is missing: take the whole row into the goal. A ✅ row means it already exists, so
  check the code before adding it again. No row means Horizon on that cloud doesn't offer it,
  unless the analysis missed it.
- **When a change ships,** update its row in the same commit (mark and note), add new rows,
  and refresh the two score tables. A feature Horizon lacks goes under *Beyond Horizon*.
- `ROADMAP.md` stays the plan and the record of the work; this file only says where things stand.

Marks: ✅ covered, 🟡 partial, ❌ missing, ⏸️ discarded by design, `*` not exercised live on both sides.

Score: (covered + half of partial) / items. Every item weighs the same; ⏸️ items are left out of
both. Counts per mark: `grep -c '^- ✅' FEATURES.md` (likewise 🟡, ❌ and ⏸️).

## Score

**96.8% parity, 29 quality-of-life improvements and 10 panels or views of its own.**

| Area | Items | Covered | Partial | Missing | Score |
|---|--:|--:|--:|--:|--:|
| Shell & settings | 10 | 10 | 0 | 0 | 100.0% |
| Project | 8 | 8 | 0 | 0 | 100.0% |
| Compute | 72 | 70 | 2 | 0 | 98.6% |
| Volumes | 38 | 36 | 2 | 0 | 97.4% |
| Network | 68 | 64 | 4 | 0 | 97.1% |
| Orchestration | 19 | 18 | 1 | 0 | 97.4% |
| Admin | 72 | 67 | 0 | 5 | 93.1% |
| Identity | 24 | 23 | 1 | 0 | 97.9% |
| **Total** | **311** | **296** | **10** | **5** | **96.8%** |

## Gaps worth fixing first

Ordered by how often a user would hit them (judgement, not measured).

1. Quota usage in *Create Volume* and *Allocate IP*.
2. Admin: hypervisor detail.

## Inventory

### Shell & settings

#### Shell & settings: Navigation and session

- ✅ Domain / user / password sign-in *
- ✅ Federated (WebSSO) sign-in *
- ✅ Project switcher
- ✅ Region switcher *
- ✅ Project and Identity dashboards
- ✅ Admin dashboard (admin role only)
- ✅ Breadcrumbs
- ✅ Sign out *
- ✅ Help link (hidden here: [ui] help_url empty)
- ✅ Change Password link (hidden here: [ui] change_password_url empty)

#### Shell & settings: User Settings

- ⏸️ Language: English and Spanish only; Horizon offers 19
- ⏸️ Time zone: no setting; dates are cut from the API's UTC timestamp
- ⏸️ Items per page: set by the operator ([ui] page_size), not per user
- ⏸️ Log lines per instance: typed per view in the Log tab, not saved per user
- ⏸️ Change password panel (in the app): only an external link; Horizon has /settings/password/

### Project

#### Project: Overview, API Access

- ✅ Limit Summary charts
- ✅ Usage period (From / To)
- ✅ Usage totals and instance table
- ✅ Download CSV Summary
- ✅ Endpoints table
- ✅ View Credentials
- ✅ Download openrc
- ✅ Download clouds.yaml

### Compute

#### Compute: Instances: list

- ✅ Table columns
- ✅ Filtering (ID, name, image, IP, flavor, key, status, AZ)
- ✅ Launch Instance button
- ✅ Bulk Delete
- ✅ Bulk Start
- ✅ Bulk Shut Off
- ✅ Bulk Soft Reboot
- ✅ Deleted instances / Changes Since (Show deleted toggle)

#### Compute: Instances: row actions

- ✅ Create Snapshot
- ✅ Associate Floating IP
- ✅ Disassociate Floating IP *
- ✅ Attach Interface
- ✅ Detach Interface
- ✅ Edit Instance
- ✅ Attach Volume
- ✅ Detach Volume
- ✅ Update Metadata
- ✅ Edit Security Groups
- ✅ Edit Port Security Groups
- ✅ Console shortcut (menu entry, opens the Console tab)
- ✅ View Log shortcut (menu entry, opens the Log tab)
- 🟡 Rescue Instance: no admin password field
- ✅ Unrescue *
- ✅ Pause / Resume *
- ✅ Suspend / Resume *
- ✅ Shelve / Unshelve *
- ✅ Resize Instance
- ✅ Confirm / Revert Resize *
- ✅ Lock / Unlock
- ✅ Soft Reboot
- ✅ Hard Reboot
- ✅ Shut Off / Start
- ✅ Rebuild Instance
- ✅ Delete Instance

#### Compute: Instances: detail

- ✅ Overview tab
- ✅ Interfaces tab (Edit Port, Edit Security Groups)
- ✅ Log tab (length, View Full Log)
- ✅ Console tab (noVNC, open alone)
- ✅ Action Log tab
- ✅ Header action menu

#### Compute: Launch Instance wizard

- ✅ Details step
- ✅ Source step (image, snapshot, volume, volume snapshot, delete on terminate)
- ✅ Create New Volume choice (hidden here: [launch] hide_create_volume)
- ✅ Flavor step
- ✅ Networks step (ordered)
- ✅ Network Ports step
- ✅ Security Groups step, each group's rules expandable
- ✅ Key Pair step, with Create Key Pair and Import Public Key *: creation not tried for real
- ✅ Configuration step (script, file, disk partition, config drive)
- ✅ Server Groups step *: roadmap 135: launch fix not yet tried for real
- ⏸️ Scheduler Hints step: roadmap 91; only the server group hint is sent
- ✅ Metadata step
- ⏸️ Quota impact (usage charts, over-quota flavor warnings): none in the wizard

#### Compute: Images

- ✅ Table and filtering
- ✅ Expandable row details
- ✅ Detail page
- ✅ Create Image (file or URL)
- 🟡 Create Image fields: no Kernel / Ramdisk selects
- ✅ Image metadata step
- ✅ Launch
- ✅ Create Volume
- ✅ Edit Image
- ✅ Update Metadata
- ✅ Delete Image
- ✅ Bulk Delete

#### Compute: Key Pairs

- ✅ Table and details (fingerprint, public key)
- ⏸️ Create Key Pair: name only, no Key Type (SSH / X509); SSH only by choice (roadmap 51)
- ✅ Import Public Key (type, file)
- ✅ Delete
- ✅ Bulk Delete

#### Compute: Server Groups

- ✅ Table
- ✅ Detail page
- ✅ Create (all four policies)
- ✅ Delete
- ✅ Bulk Delete

### Volumes

#### Volumes: Volumes

- ✅ Table and filtering
- 🟡 Create Volume: no Group select and no quota bar
- ✅ Accept Transfer
- ✅ Bulk Delete
- ✅ Edit Volume
- 🟡 Extend Volume *: no quota bar
- ✅ Attach (Manage Attachments)
- ✅ Detach
- ✅ Create Snapshot
- ✅ Change Volume Type (migration policy)
- ✅ Upload to Image
- ✅ Update Metadata
- ✅ Launch as Instance
- ✅ Create Transfer
- ✅ Delete Volume
- ✅ Detail: overview, attachments, metadata
- ✅ Detail: snapshots
- ✅ Detail: messages

#### Volumes: Snapshots

- ✅ Table and filtering
- ✅ Create Volume
- ✅ Launch as Instance
- ✅ Edit Snapshot
- ✅ Update Metadata
- ✅ Delete
- ✅ Bulk Delete
- ✅ Detail: overview, metadata
- ✅ Detail: messages *

#### Volumes: Groups and Group Snapshots

- ✅ Groups table
- ✅ Create Group *
- ✅ Edit Group *
- ✅ Manage Volumes *
- ✅ Create Group Snapshot *
- ✅ Clone Group *
- ✅ Delete Group *
- ✅ Group Snapshots table
- ✅ Create Group from snapshot *
- ✅ Delete Group Snapshot *
- ✅ Group and group-snapshot detail pages *

### Network

#### Network: Network Topology

- ✅ Topology view (small / normal)
- ✅ Graph view
- ✅ Launch Instance / Create Network / Create Router
- ✅ Node popover with View details
- ⏸️ Popover: Open Console: not offered
- ⏸️ Popover: Delete resource: not offered

#### Network: Networks

- ✅ Table and filtering
- ✅ Create Network (wizard with subnet; MTU for admins only)
- ✅ Edit Network
- ✅ Delete
- ✅ Bulk Delete
- ✅ Create Subnet
- 🟡 Create Subnet: IPv6 modes, pools, DNS, host routes *
- ✅ Edit Subnet (name, gateway, DHCP, pools, DNS, host routes) *
- ✅ Delete Subnet, bulk delete
- ✅ Create Port
- ✅ Edit Port
- ✅ Delete Port, bulk delete
- ✅ Detail: Overview tab
- ✅ Detail: Subnets tab
- ✅ Detail: Ports tab
- ✅ Subnet and port detail pages

#### Network: Routers

- ✅ Table and filtering
- ✅ Create Router
- ✅ Edit Router
- ✅ Set Gateway
- ✅ Clear Gateway
- ✅ Delete, bulk delete
- ✅ Detail: Overview
- ✅ Detail: Interfaces (add, delete, bulk)
- ✅ Detail: Static Routes (add, delete)

#### Network: Security Groups

- ✅ Table
- ✅ Create
- ✅ Edit
- ✅ Delete, bulk delete
- ✅ Manage Rules page
- ✅ Add Rule: rule templates (SSH, HTTP, All TCP...) *
- ✅ Add Rule: protocol: TCP, UDP, ICMP, none, or another by number or name *
- 🟡 Add Rule: ICMP type and code: share the two port fields
- ✅ Add Rule: remote CIDR / group, direction, ethertype
- ✅ Delete Rule, bulk delete

#### Network: Floating IPs

- ✅ Table and filtering
- 🟡 Allocate IP To Project: no quota bar (DNS fields need the `dns` plugin)
- ✅ Associate
- ✅ Disassociate *
- ✅ Release, bulk release
- ✅ Port forwarding rules per floating IP
- 🟡 List all port forwarding rules: no all-addresses view
- ✅ Detail page

#### Network: Load Balancers

No load balancer exists in either project: Moonlight checked from source and roadmap 54 only.

- ✅ Table
- ✅ Create Load Balancer wizard (5 steps)
- ✅ Bulk Delete
- ✅ Edit / Delete / Failover *
- ✅ Associate / Disassociate floating IP *
- ✅ Listeners: create, edit, delete *
- ✅ Pools: create, edit, delete *
- ✅ Members: add, edit, remove *
- ✅ Health monitor *
- ✅ L7 policies and rules *
- ✅ Detail pages *

#### Network: Trunks

Moonlight hides Trunks from non-admins ([plugins] admin_managed); Horizon shows them to members.

- ✅ Table
- ✅ Create Trunk (details, parent port, subports)
- ✅ Edit Trunk *
- ✅ Add / remove subports *
- ✅ Delete, bulk delete *
- ✅ Detail page *

#### Network: Network QoS

Same admin_managed rule as Trunks.

- ✅ Table
- ✅ Row details / detail page
- ✅ Create Policy
- ✅ Delete, bulk delete

### Orchestration

#### Orchestration: Stacks

- ✅ Table and filtering
- ✅ Launch Stack (file, direct input, URL, environment)
- ✅ Preview Stack
- ✅ Check / Suspend / Resume (row)
- ✅ Check / Suspend / Resume (bulk)
- ✅ Change Template
- ✅ Delete, bulk delete
- ✅ Detail: Topology
- ✅ Detail: Overview
- ✅ Detail: Resources
- ✅ Detail: Events
- ✅ Detail: Template

#### Orchestration: Resource Types, Template Versions, Generator

- ✅ Resource Types list and detail
- ✅ Template Versions list and detail
- ✅ Generator: drag and drop canvas
- ✅ Generator: template version, parameters, outputs
- ✅ Generator: download / launch
- 🟡 Generator: drafts: one autosaved draft; no named Save/Load, Import or Export
- ✅ Generator: Clear Canvas

### Admin

#### Admin: Overview, Hypervisors, Host Aggregates

- ✅ Usage Overview (all projects, period, CSV)
- ✅ Hypervisor tab
- ❌ Hypervisor detail (instances on a host): host names are not links
- ✅ Compute Host tab
- ✅ Enable / Disable Service
- ✅ Evacuate Host (down hosts) / Migrate Host (disabled hosts) *
- ✅ Resource Provider tab
- ✅ Aggregates and availability zones tables
- ✅ Create / Edit / Delete aggregate
- ✅ Manage Hosts
- ✅ Aggregate Update Metadata

#### Admin: Instances

- ✅ Table, server-side filters, paging
- ✅ Edit Instance
- ✅ Console / Log (from detail)
- ✅ Create Snapshot
- ✅ Pause / Suspend / Shelve
- ✅ Migrate
- ✅ Live Migrate
- ✅ Soft / Hard Reboot, Shut Off
- ✅ Delete, bulk delete
- ❌ Rescue Instance: deliberately dropped from the Admin menu
- ❌ Rebuild Instance: deliberately dropped from the Admin menu

#### Admin: Flavors and Images

- ✅ Flavors table and filters
- ✅ Create Flavor (info and access)
- ✅ Delete, bulk delete
- ✅ Flavor Update Metadata
- ✅ Images table (owner column)
- ✅ Create Image
- ✅ Edit Image
- ✅ Update Metadata (image)
- ✅ Delete, bulk delete
- ❌ Launch (admin images): use Project > Images
- ❌ Create Volume (admin images): use Project > Images

#### Admin: Volume

- ✅ Volumes table, filters, paging
- ✅ Manage Volume
- ✅ Unmanage Volume
- ✅ Update Volume Status
- ✅ Migrate Volume
- ✅ Volume Update Metadata
- ✅ Delete volume
- ✅ Snapshots table
- ✅ Snapshot Update Status / Metadata / Delete
- ✅ Volume Types: create, edit, delete
- ✅ Extra specs
- ✅ Edit Access *
- ✅ Encryption: create, update, delete
- ✅ QoS Specs: create, manage specs, consumer, delete
- ✅ QoS association
- ✅ Group Types: create, edit, delete, specs
- ✅ Groups and Group Snapshots (read)

#### Admin: Network

- ✅ Networks table, filters, paging
- ✅ Create Network (provider fields)
- ✅ Edit Network (shared, external)
- ✅ Delete Network
- ✅ Create Subnet
- ⏸️ Edit / Delete subnet of another project's network: Subnets tab has no actions there
- ⏸️ Ports on another project's network: create and edit; delete not seen
- ✅ Subnet Used / Free IPs columns (on the network's page) *
- ✅ DHCP Agents tab (add / remove agent; hidden when no agents) *
- ✅ DHCP Agents count column (hidden when no agents)
- ✅ Routers: create, edit, delete
- ✅ Floating IPs: allocate, disassociate, release
- ✅ Trunks table
- ✅ RBAC Policies: create, edit, delete, detail

#### Admin: System

- ✅ Default quotas tables
- ✅ Update Defaults
- ✅ Metadata Definitions: table and detail
- ✅ Import Namespace
- ✅ Edit / Delete Namespace
- ✅ Update Associations
- ✅ System Information: Services
- ✅ Compute services
- ✅ Block storage services
- ✅ Network agents

### Identity

#### Identity: Projects

- ✅ Table and filtering
- 🟡 Create Project: members and groups can't be assigned in the same form
- ✅ Edit Project
- ✅ Delete, bulk delete
- ✅ Set as Active Project
- ✅ Manage Members (from the detail page)
- ✅ Modify Groups (from the detail page)
- ✅ Modify Quotas
- ⏸️ View Usage (one project): only the all-projects table in Admin > Overview
- ✅ Detail: Overview, Users, Groups

#### Identity: Users, Groups, Roles, Application Credentials

- ✅ Users table
- ✅ Create User (with primary project and role): roadmap 128: intermittent failure reported
- ✅ Edit User
- ✅ Change Password
- ✅ Enable / Disable
- ✅ Delete, bulk delete
- ✅ User detail: overview, role assignments, groups
- ✅ Groups table
- ✅ Create / Edit / Delete group
- ✅ Group Manage Members
- ✅ Roles table
- ✅ Create / Edit / Delete role
- ✅ Application Credentials table and detail
- ✅ Create Application Credential (with downloads)
- ✅ Delete, bulk delete

## Beyond Horizon

### Quality-of-life improvements

#### Look and feel

1. Light / dark / system theme
2. Language switch without reload
3. Responsive phone layout
4. Running version shown in the user menu
5. Power state and network and router admin state as coloured pills
6. Each row's main action and Edit as one-click icons, with every action in a menu

#### Tables and navigation

7. Project switcher with a search box
8. Instant multi-term filter and column sort on every list
9. Refresh button per table, turning once on click
10. Backend cost chip (API calls and seconds)
11. Copy-to-clipboard on detail values
12. Friendly error pages with technical details and a way back
13. Availability-zone pills and lock icon
14. Image metadata pills (list and Launch)

#### Console

15. Fit / 1:1 toggle, remembered in the browser
16. Console frame sized to the window and resizable

#### Dialogs and writes

17. Flavor family and vCPU filters, too-small flavors marked
18. openstack CLI equivalent in the result dialog (some actions; roadmap 129)
19. API requests shown in the result dialog
20. Server-enforced off / dry-run / on write modes
21. Long bulk actions run in the background with a progress card

#### Extra abilities inside Horizon panels

22. Add router interface by existing port
23. List and cancel pending volume transfers
24. Admin: force delete and reset state for stuck resources
25. Network Topology: list view and centre button
26. Create Load Balancer: a diagram of what is being built, each box opening its step
27. Admin: unhealthy-service counters on the Hypervisor, Compute Host and System Information tabs
28. Admin: host names link to the instances running on them
29. Admin: *Drain Host* (disable a compute host and move its instances off in one action),
    and a *Drained* pill on Compute Host rows

### Panels and views of its own

Against the Horizon analysed; other Horizon installs may have plugins for some of these.

- Project > Quotas (every quota with usage, editable with permission)
- Network > Firewall (FWaaS v2 groups, policies, rules), plus its Admin view
- Key Manager: Secrets, Containers, Orders, ACLs
- Monitoring: Alarms (Aodh) with PromQL and schedule wizards
- Admin > Volume > Storage Pools
- Edit Volume: *Enable Secure Boot* (the image properties that boot the volume with UEFI and
  Secure Boot)
- System Information > Detected capabilities
- Admin > System > Stuck Resources (servers, volumes and snapshots stuck in a transient state)
- Admin search by ID, IP, MAC or name across every project
- Admin > System > Unused Resources (volumes, floating IPs, ports, snapshots, security groups
  and networks nothing uses, with bulk delete)
- Admin > Hypervisors > Capacity (how many more instances of each flavor fit)

## Limitations

- Items that `moonlight.conf` hides count as covered and say so.
- Not counted: what that Horizon doesn't offer (*Retrieve Password*, roadmap 152; volume backups;
  domains).
- Not compared: behaviour after submitting, validation messages, error handling, policy differences
  per role, performance, accessibility.
- Load balancers had no objects, so their actions come from the source code.
