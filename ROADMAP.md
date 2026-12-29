# Moonlight roadmap

Next steps after the PoC (read-only Project dashboard + dry-run writes). Each item has a
goal and a **brief implementation note** so the work can be resumed in a fresh session.
Read `AGENTS.md` first (safety rules, recipes, gotchas).

## Ground rules for every item

- Writes only through `OsAction` → `server::actions::apply` (server-enforced
  `off` / `dry-run` / `on`). Every new action gets a dry-run test asserting the exact JSON.
- Verify against production **in dry-run only**; real writes only against a test cloud.
- New UI strings go in `src/i18n.rs` (EN + ES), new resources are linked everywhere they appear.

| #   | Item                                                                                             | Priority | Size | Depends on                  |
| --- | ------------------------------------------------------------------------------------------------ | -------- | ---- | --------------------------- |
| 1   | ✅ Image name for volume-booted instances                                                         | —        | S    | —                           |
| 2   | ✅ Multi-step modal (wizard) for complex creation                                                 | —        | M    | 4 (nice to have)            |
| 3   | ✅ `moonlight.conf` settings, oslo.config-style layering                                          | —        | M    | —                           |
| 4   | ✅ Custom dropdown component                                                                      | —        | M    | —                           |
| 5   | ✅ Horizon feature parity: missing panels (LB, Trunks, QoS, Volume Groups, Backups)                 | —        | L    | 19, 2, 10                   |
| 6   | ✅ Availability-zone pills + lock icon in instances                                               | —        | S    | microversion header (see 1) |
| 7   | ✅ Key pair generation                                                                            | —        | S    | —                           |
| 8   | ✅ Image owner → project name                                                                     | —        | S    | —                           |
| 9   | ✅ Flavor details popover on hover                                                                | —        | S    | —                           |
| 10  | ✅ Bulk "Delete xxxx" buttons per section                                                         | —        | M    | —                           |
| 11  | ✅ Indeterminate progress bar for instances with an ongoing task                                  | —        | S    | —                           |
| 12  | ✅ Hide flavor extra specs (popover and instance detail)                                          | —        | XS   | —                           |
| 13  | ✅ 🐞 FIX: row action menus clipped by the table                                                   | —        | S    | —                           |
| 14  | ✅ Friendly error page with a "back to safety" button                                             | —        | M    | —                           |
| 15  | ✅ AZ pills: outline only, no fill                                                                | —        | XS   | —                           |
| 16  | ✅ Copy-to-clipboard on key fields of detail views                                                | —        | S    | —                           |
| 17  | ✅ Instances list: move the busy bar to the *Task* column                                         | —        | XS   | 11                          |
| 18  | ✅ Dark mode                                                                                      | —        | M    | —                           |
| 19  | ✅ Modules: show panels by service/extension availability                                         | —        | M    | 14                          |
| 20  | ✅ Network Topology (Topology + Graph tabs)                                                       | —        | M    | 18 (colours)                |
| 21  | ✅ Instance actions parity (resize, rebuild, shelve, interfaces, …)                               | —        | L    | 10 (bulk)                   |
| 22  | ✅ Volume actions parity (retype, upload to image, transfer, tabs)                                | —        | M    | 19 (groups)                 |
| 23  | ✅ Overview usage summary (date range + CSV)                                                      | —        | S    | —                           |
| 24  | ✅ API Access: credentials, `openrc` and `clouds.yaml` downloads                                  | —        | S    | —                           |
| 25  | ✅ Metadata editor (instances, images, volumes, snapshots) ([#1]) | —        | M    | —                           |
| 26  | ✅ Router static routes: add and delete                                                           | —        | S    | 19 (extension)              |
| 27  | ✅ Small parity gaps: large projects (columns and links ✅)                                        | —        | S    | 3, 19                       |
| 28  | ✅ Modal sizes fitted to their content (S / M / L)                                                | —        | S    | —                           |
| 29  | ✅ Horizon `local_settings.py` parity in `moonlight.conf`                                         | —        | M    | 3                           |
| 30  | ✅ *Enable SNAT* checkbox in *Edit Router*                                                        | —        | S    | 19 (extension)              |
| 31  | ✅ Instance *Log* and *Console* tabs                                                              | —        | M    | 19, 21                      |
| 32  | ✅ Flavor popover: drop the *Ephemeral Disk* and *Swap* rows                                      | —        | XS   | 9                           |
| 33  | ✅ *Edit Image* with Horizon's fields                                                             | —        | S    | — (metadata: 25)            |
| 34  | ✅ Hide actions on resources the project doesn't own (external networks, `default` group)         | —        | S    | —                           |
| 35  | Policy-aware actions: the cloud's custom roles (`power_user`)                                    | P2       | M    | 30                          |
| 36  | ✅ Usage Summary lists deleted instances                                                          | —        | XS   | 23                          |
| 37  | ✅ Instance detail: rules per security group, *Image ID*                                          | —        | XS   | —                           |
| 38  | ✅ Small gaps from the Horizon review (October 2026)                                              | —        | S    | —                           |
| 39  | ✅ Language and Theme inside the user menu                                                        | —        | S    | 18                          |
| 40  | ✅ *Any Availability Zone* instead of *— None —* in zone selectors                                | —        | XS   | —                           |
| 41  | ✅ Launch: load the customization script from a file                                              | —        | S    | 2                           |
| 42  | ✅ Instance menu: *Edit Security Groups* (all the instance's ports)                               | —        | S    | —                           |
| 43  | ✅ Security group pickers with a filter (*Allocated / Available*) when editing                    | —        | S    | 42                          |
| 44  | ✅ Instance *Interfaces* tab: *Edit Security Groups* and *Edit Port*, as Horizon                  | —        | M    | 43                          |
| 45  | 🚧 *Create Image* (from a file or a URL) ([#2])                                                            | P2       | L    | 33, 41                      |
| 46  | ✅ Refresh volumes and snapshots while they change state                                          | —        | S    | 11                          |
| 47  | ✅ 🐞 FIX: long row menus (instances) run off the screen                                           | —        | XS   | 13                          |
| 48  | ✅ 🔒 Request boundary: same-origin check and safe IDs in API paths                                | —        | M    | —                           |
| 49  | ✅ 🔒 Session and response hardening (secure cookies, headers, logout)                             | —        | S    | 29                          |
| 50  | ✅ 🔒 Sign-in throttling and error details kept on the server                                      | —        | S    | 14                          |
| 51  | ✅ Key pairs: show the *Type*, and a *Key Type* selector (SSH / X509)                             | —        | S    | 7                           |
| 52  | ✅ Server group detail page (name links to it; members listed)                                    | —        | S    | —                           |
| 53  | ✅ 🐞 FIX: *Create Load Balancer* fails without a pool name; *— None —* listed twice               | —        | XS   | 5                           |
| 54  | ✅ Load balancers to octavia-dashboard parity: members, options, TLS, L7, zones                   | —        | L    | 5, 53                       |
| 55  | ✅ Key Manager (Barbican): Secrets and Containers panels                                          | —        | M    | 19                          |
| 56  | ✅ Images list: no *Owner* column; a row drawer with the image's metadata                         | —        | S    | 25                          |
| 57  | ✅ Identity dashboard (Projects, Users, Groups, Roles, Application Credentials, Domains)          | —        | L    | 14, 19                      |
| 58  | ✅ Key Manager: *Orders* (Barbican generates a key or an RSA key pair) ([#3])                              | —        | S    | 55                          |
| 59  | Key Manager: the project's preferred secret store (multiple-store Barbican) ([#4])                      | P3       | S    | 55                          |
| 60  | ✅ 🐞 FIX: *Usage Summary* shows `-0.00` for zero consumption                                      | —        | XS   | 23                          |
| 61  | ✅ Security group *Add Rule*: help text under every field                                         | —        | XS   | —                           |
| 62  | ✅ Orchestration (Heat): Stacks, Resource Types, Template Versions                                | —        | L    | 19                          |
| 63  | ✅ 🔒 Trusted client address, atomic sign-in counter, redacted session `Debug`                     | —        | S    | 50                          |
| 64  | ✅ Neutron name lookups filtered by project                                                       | —        | S    | —                           |
| 65  | ✅ `api.rs` server-function helper, automatic call counts, review cleanups                        | —        | M    | —                           |
| 66  | ✅ Short per-project cache for name lookups (flavors, images, networks, volumes)                  | —        | M    | 64                          |
| 67  | ✅ 🔒 Test that every `OsAction` path parameter goes through `check_id`                            | —        | S    | 48                          |
| 68  | ⏸ DNS (Designate): zones, record sets, reverse DNS of floating IPs ([#5])                                 | P3       | M    | 5, 19                       |
| 69  | ⏸ Object Store (Swift): containers and objects ([#6])                                                     | P3       | L    | 5, 19                       |
| 70  | ⏸ Shares (Manila): shares, snapshots, share networks ([#7])                                               | P3       | L    | 5, 19                       |
| 71  | ⏸ Container Infra (Magnum): clusters and cluster templates ([#8])                                         | P3       | M    | 5, 19                       |
| 72  | ✅ Instances list: the *Age* column wraps onto two lines so the table fits (Spanish)              | —        | XS   | —                           |
| 73  | ✅ Networks list: no selection checkbox on networks the project can't change (external, shared)   | —        | XS   | —                           |
| 74  | ✅ Network Topology: tell external and shared networks apart from the project's own               | —        | S    | 20                          |
| 75  | ✅ Key Manager: ACL management for secrets (and containers)                                       | —        | M    | 55, 57 (user picker)        |
| 76  | ✅ Expired session: server function calls get their error, dialogs say so                         | —        | XS   | —                           |
| 77  | ✖ Keep the session alive while the user is active (`[session] idle_minutes`)                     | —        | M    | 49, 76                      |
| 78  | ✅ Result dialog: requests without numbers, and `[ui] show_requests`                              | —        | S    | —                           |
| 79  | ✅ Alarming (Aodh): alarms list, detail, history, create/edit/delete ([#9])                              | —        | L    | 62                          |
| 80  | ✅ 🔒 WebSSO sign-in (OIDC/SAML via Keystone)                                                      | —        | L    | 48, 49, 57                  |
| 81  | ✅ Write the server log to a file (`[log] file`, rotation)                                        | —        | S    | —                           |
| 82  | ✅ Project › Quotas: every quota of the project, with usage, editable with permission             | —        | M    | 57                          |
| 83  | ✅ WebSSO sessions are slower (≈0.5 s → 1.2 s): measure where the time goes, fix Moonlight's part | —        | S    | 80                          |
| 84  | ✅ Server log: with `keep = 1`, every restart deletes the current log file                        | —        | S    | 81                          |
| 85  | ✅ Admin dashboard (Horizon's *Admin*: Compute, Volume, Network, System)                          | —        | L    | 19, 57, 82                  |
| 86  | ✅ Usage Summary: localised thousands separators                                                  | —        | XS   | 23, 60                      |
| 87  | ✅ Long bulk actions run in the background, with a progress notification                         | —        | M    | —                           |
| 88  | ✅ Server-side paging and filters for the big Admin lists (Instances, Volumes, Floating IPs…) ([#10])     | —        | L    | 85                          |
| 89  | ✅ Admin dashboard refinements (item 85's leftovers) ([#11])                                                 | —        | M    | 85, 88                      |
| 90  | Volume Backups leftovers (from item 5) ([#12])                                                            | P3       | M    | 5                           |
| 91  | Scheduler Hints step in Launch Instance (from item 5) ([#13])                                            | P3       | S    | 5, 2                        |
| 92  | ✅ Heat Template Generator (from item 62) ([#14])                                                        | —        | L    | 62                          |
| 93  | 🚧 Firewall (FWaaS v2): firewall groups, policies and rules ([#15]) | P2 | L | 19 |
| 94 | Admin › Network › Firewall: every project's firewall groups, policies and rules ([#16]) | P3 | M | 93, 85 |
| 95 | *Create Image* › *File* (`direct`): a token that can only upload, not the session's ([#17]) | P3 | M | 45, 57 |
| 96 | ✅ Tab bars show a pointless scroll control | — | XS | — |
| 97 | ✅ Inline documentation: doc comments on every module and function, rustdoc clean | — | M | — |
| 98 | ✅ Subtle CSS motion on tabs, nav bars, menus and dialogs | — | S | 96 |
| 99 | ✅ 🐞 FIX: the VNC console doesn't fit its frame; the last lines are cut off | — | S | 31 |
| 100 | ✅ Network Topology: a note instead of the drawing when the project sees too many networks | — | S | 20, 29 |
| 101 | ✅ Phone view: fold the header's bars and menus into one or two buttons | — | M | 39, 96 |
| 102 | ✅ 🔒 WebSSO login CSRF: the start route becomes a same-origin POST; optional strict origin | — | S | 80 |
| 103 | 🚧 Tables keep filter, sort and drawers across refetches; keyed rows; debounced search | P2 | M | 46, 88 |
| 104 | ✅ Full lists send a page size of 1000; lookup-cache misses coalesce | — | S | 66 |
| 105 | ✅ rustfmt in the workflow, and a CI workflow that runs the AGENTS.md checks | — | S | — |
| 106 | ✅ Split the four giant files: `model.rs`, `ops.rs`, `actions::apply`, and the test modules | — | M | 105 |
| 107 | ✅ 🔒 HTTPS listener: `[server] tls_cert_file` / `tls_key_file`, reloaded on renewal | — | M | 3, 49 |
| 108 | Graceful shutdown on `SIGTERM`: stop accepting, drain open requests, flush the log | P2 | S | 81, 107 |
| 109 | ✅ Admin › Flavors: *Metadata* column says *Yes* / *No*; the specs in a popover on the *Yes* | — | S | 9, 85 |
| 110 | ✅ *Associate Floating IP*: a filter box in the port dropdown, whatever the list's length | — | XS | 4 |
| 111 | ✅ *Create Application Credential*: *Expiration Date* and *Expiration Time* on one row | — | XS | 57 |
| 112 | ✅ Project › Quotas: who sees *Edit Quotas* (`[ui] quota_edit = all / admin / off`) | — | S | 82, 29 |
| 113 | ✅ Project › Quotas: readable labels for the firewall quotas (not `firewall_group`) | — | XS | 82, 93 |
| 114 | ✅ Login page: a background image per theme (`public/background-{light,dark}.jpeg`) instead of the two-colour band | — | XS | — |
| 115 | ✅ Admin › Networks: the network type (`flat`, `vlan`, `vxlan`, `geneve`…) in the list and the detail page | — | XS | 85 |
| 116 | ✅ *QoS Policy* selects: two policies with the same name show their IDs, greyed, after the name | — | S | 5 |
| 117 | ✅ Dialogs: animate the size change when a wizard's content grows or shrinks (step, shown fields, result) | — | S | 98 |
| 118 | ✅ *Launch Instance*: choosing a flavor raises the new volume's size to its root disk, never lowers it | — | XS | 2 |
| 119 | ✅ Admin › Volume › Storage Pools: each Cinder backend pool's capacity (total, free, allocated, provisioned) and volume count | — | S | — |
| 120 | 🚧 Load testing: Goose scenarios against a fake OpenStack, the same against the test cloud, `criterion` on the mappers | P3 | L | — |
| 121 | ✅ *Your session has expired* dialog: one *Sign In* button, no *Close* that leads to the login page anyway | — | XS | 76 |
| 122 | ✅ Dialog help: long footnotes behind an (i), fuller (i) for complex fields, Horizon's contextual help in steps and dialogs ([#18]) | — | L | — |
| 123 | ✅ *Launch Instance*: `[launch] hide_create_volume` hides *Create New Volume* and keeps `create_volume`'s choice | — | S | 118 |
| 124 | ✅ Compute › Instances: a *Show deleted* toggle next to the filter box lists deleted instances too | — | M | 88 |
| 125 | ✅ Login page: an eye icon instead of the *Show* / *Hide* text to reveal the password | — | XS | — |
| 126 | ✅ 🐞 FIX: *Create Subnet*: *Disable Gateway* leaves the *Gateway IP* value in the field | — | XS | — |
| 127 | ✅ Router detail: show the external gateway's QoS policy | — | S | — |
| 128 | 🐞 FIX: *Create User* (local users, e.g. in the pokemon project): the dialog sometimes closes unexpectedly, other times *user created but no id returned* | P2 | S | — |
| 129 | 🚧 A *CLI equivalent* in the result dialog: the `openstack` commands for instance, network and router creation ([#19]) | P3 | M | — |
| 130 | ✅ Image metadata pills under the image's name in Compute › Images and the *Launch Instance* › *Source* step, from a `[images]` list of property keys | — | M | 56 |
| 131 | Glance image sharing: *Share Image* (members), *Unshare*, and *Accept* / *Reject* an image shared with the project ([#20]) | P3 | L | 56 |
| 132 | ✅ 🐞 FIX: Instance snapshots of a volume-backed instance are listed as plain images (Compute › Images, *Launch Instance* › *Source*) ([#21]) | — | S | 56 |
| 133 | ✅ Images list: every row the same (tall) height, whether or not the image has metadata pills | — | XS | 130 |
| 134 | ✅ Instances list: the *from volume* tag always on its own line under the image name | — | XS | — |
| 135 | 🚧 🐞 FIX: *Launch Instance* with a server group fails with "OpenStack rejected the request" | P1 | S | — |
| 136 | ✅ Router detail › *Interfaces*: row checkboxes and a *Delete Interfaces* button, as Horizon | — | S | — |
| 137 | ✅ Network detail › *Subnets*: row checkboxes and a *Delete Subnets* button, as Horizon | — | S | — |
| 138 | ✅ *Add Interface* to a router with an optional *IP Address*, so a second router can use the same subnet | — | S | — |
| 139 | ✅ *Associate Floating IP* on a load balancer, as Horizon: from the list row too, picking a free IP or allocating one from a pool, and from Network › Floating IPs ([#22], [#24], [#25]) | — | M | 54 |
| 140 | ✅ *Create Port* to Horizon parity: port security, MAC address, VNIC type, device ID and owner ([#23], [#26]) | — | S | 44 |
| 141 | ✅ Network detail › *Ports*: row checkboxes and a *Delete Ports* button, as Horizon ([#27]) | — | S | 137 |
| 142 | ✅ Load balancer detail: row checkboxes and bulk delete on *Listeners*, *Pools*, *Members*, *Health Monitors* and *L7 Policies*, as Horizon ([#28]) | — | M | 54 |
| 143 | ✅ Mística branding (Telefónica design system) with a Cloud Portal layout: blue top bar, left sidebar | — | L | 18 |
| 144 | ✅ *Create Application Credential*: Mística controls, access rule example in the (i), a red *Unrestricted* check, *Now* as an icon chip | — | S | 143 |
| 145 | ✅ Plugins managed by admins only: everyone still uses what they offer (a QoS policy in a select), only admins get the panel and its writes | — | M | 5 |
| 146 | ✅ 🐞 FIX: deleting a resource from its own detail page goes back to the list, not to *This resource does not exist* | — | S | — |
| 147 | ✅ *Launch Instance* redesign: evenly spaced stepper, fields sized to their content, a *Metadata* step, Mística controls | — | L | 143 |
| 148 | ✅ The other multi-step wizards (*Create Load Balancer*, *Create Network*…) laid out as *Launch Instance* | P3 | L | 147 |
| 149 | ✅ Upgrade `openstack_sdk` from 0.22.8 to 0.24 | — | M | — |
| 150 | ✅ Key Manager on the SDK's own module (`openstack-sdk-key-manager`), once upstream completes it | — | M | 149, 55, 58, 75 |
| 151 | ✅ Volumes: list and cancel pending volume transfers (*Cancel Transfer*) | — | S | 22 |
| 152 | *Retrieve Password* on instances, decrypted in the browser with the key pair's private key | P3 | M | — |
| 153 | 🚧 Admin › Hypervisors › Compute Host: *Evacuate Host* and *Migrate Host* | P2 | M | 85, 87 |
| 154 | ✅ Network detail for admins: free IPs per subnet, and the network's DHCP agents (add, remove) | — | S | 85 |
| 155 | ✅ Load balancers: statistics, status tree and *Failover* | — | M | 54 |
| 156 | ✅ Admin rescue for stuck resources: *Reset State* and *Force Delete* | — | M | 85, 89 |
| 157 | ✅ Alarm detail: a refresh button on the *History* tab | — | XS | 79 |
| 158 | ✅ Alarms: recreate on edit, for Aodh without the fix for bug #2173654 | — | S | 79 |
| 159 | ✅ Prometheus alarms: a *Query wizard* beside the raw PromQL editor ([#42]) | — | M | 79 |
| 160 | ✅ *Add Interface* to a router by an existing port, as a second option beside the subnet | — | S | 138 |
| 161 | ✅ *Edit Subnet*: gateway, allocation pools and host routes | — | S | — |
| 162 | ✅ Security group rules: rule templates and other IP protocols | — | S | — |
| 163 | ✅ *Launch Instance*: create or import a key pair inside the wizard | — | M | 7, 51 |
| 164 | ✅ Small fields Horizon has and Moonlight lacks (description, bootable, MTU, DNS, disk) | — | M | — |
| 165 | ✅ Pills for *Power State* (instances) and *Admin State* (networks, routers) | — | XS | — |
| 166 | ✅ Row actions as Mística icon buttons and a ⋮ menu, instead of the split button | — | M | — |
| 167 | ✅ Volume snapshot detail: metadata and Cinder's messages | — | XS | — |
| 168 | ✅ Overview hour totals above 99,999,999 in powers of ten (Project and Admin) | — | XS | 86 |
| 169 | ✅ *Console* and *View Log* shortcuts in the instance actions menu | — | XS | — |
| 170 | ✅ Instance *Log* tab: Mística's *Counter* for the number of lines | — | XS | — |
| 171 | ✅ *Launch Instance*: see each security group's rules in the *Security Groups* step | — | S | — |
| 172 | ✅ Refresh button: a short animation on click | — | XS | — |
| 173 | ✅ *Create Load Balancer*: a diagram of what is being built | — | M | — |
| 174 | ✅ Admin: unhealthy-service counters on the Hypervisors and System Information tabs | — | M | 85, 153 |
| 175 | ✅ Admin: global search by ID, IP, MAC or name, jumping to the resource | — | M | 85, 88 |
| 176 | 🚧 Admin › Unused resources: find what nobody uses, and delete it in bulk | P3 | M | 85, 88, 10 |
| 177 | ✅ Admin › Stuck resources: instances, volumes and snapshots in a transient state for too long | — | S | 156, 88 |
| 178 | ✅ Admin › Hypervisors: *Drain Host*, one action to disable a host and move its instances off | — | M | 153 |
| 179 | ✅ Admin › Hypervisors: instances of a host one click away, and host names as links | — | XS | 85, 88 |
| 180 | Admin › Quotas overview: projects near or over their quota | P3 | M | 82, 85 |
| 181 | ✅ Admin › Capacity: how many more instances of each flavor fit | — | M | 85, 153 |
| 183 | ✅ Dialogs: fields that appear or disappear fade, so what is below slides | — | S | 98, 117 |
| 185 | 🚧 Volumes: an *Enable Secure Boot* switch on *Edit Volume* | P2 | S | — |

[#1]: https://github.com/dmbuil/moonlight-rs/issues/1
[#2]: https://github.com/dmbuil/moonlight-rs/issues/2
[#3]: https://github.com/dmbuil/moonlight-rs/issues/3
[#4]: https://github.com/dmbuil/moonlight-rs/issues/4
[#5]: https://github.com/dmbuil/moonlight-rs/issues/5
[#6]: https://github.com/dmbuil/moonlight-rs/issues/6
[#7]: https://github.com/dmbuil/moonlight-rs/issues/7
[#8]: https://github.com/dmbuil/moonlight-rs/issues/8
[#9]: https://github.com/dmbuil/moonlight-rs/issues/9
[#10]: https://github.com/dmbuil/moonlight-rs/issues/10
[#11]: https://github.com/dmbuil/moonlight-rs/issues/11
[#12]: https://github.com/dmbuil/moonlight-rs/issues/12
[#13]: https://github.com/dmbuil/moonlight-rs/issues/13
[#14]: https://github.com/dmbuil/moonlight-rs/issues/14
[#15]: https://github.com/dmbuil/moonlight-rs/issues/15
[#16]: https://github.com/dmbuil/moonlight-rs/issues/16
[#17]: https://github.com/dmbuil/moonlight-rs/issues/17
[#18]: https://github.com/dmbuil/moonlight-rs/issues/18
[#19]: https://github.com/dmbuil/moonlight-rs/issues/19
[#20]: https://github.com/dmbuil/moonlight-rs/issues/20
[#21]: https://github.com/dmbuil/moonlight-rs/issues/21
[#22]: https://github.com/dmbuil/moonlight-rs/issues/22
[#23]: https://github.com/dmbuil/moonlight-rs/issues/23
[#24]: https://github.com/dmbuil/moonlight-rs/issues/24
[#25]: https://github.com/dmbuil/moonlight-rs/issues/25
[#26]: https://github.com/dmbuil/moonlight-rs/issues/26
[#27]: https://github.com/dmbuil/moonlight-rs/issues/27
[#28]: https://github.com/dmbuil/moonlight-rs/issues/28
[#42]: https://github.com/dmbuil/moonlight-rs/issues/42

Done: **1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
26, 27, 28, 29, 30, 31, 32, 33, 34, 36, 37, 38, 39, 40, 41, 42, 43, 44, 46, 47, 48, 49, 50, 51, 52,
53, 55, 54, 56, 57, 60, 61, 62, 63, 64, 65, 66, 67, 72, 73, 74, 75, 76, 78, 80, 81, 82, 83, 84,
85, 86, 87, 88, 89, 92, 96, 98, 99, 100, 101, 104, 105, 106, 107, 109, 110, 111, 58, 112, 113,
114, 97, 115, 116, 117, 118, 119, 121, 122, 123, 124, 125, 126, 127, 130, 132, 133, 134, 136, 137,
138, 141, 140, 139, 142, 102, 144, 143, 145, 146, 147, 148, 149,
150, 151, 155, 79, 158, 159, 157, 156, 160, 161, 162,
163, 154, 165, 166, 164, 168, 169, 170, 171, 172, 173, 174, 175, 177, 178, 179, 181, 183**.
Next: **35**.

⏸ = postponed: it cannot be done for now (see the item's note); it is not in `Next:`.

✖ = discarded by the user: it will not be done (see the item's note); do not propose it again.

Priority: **P1** = used daily by operators, or blocks safe use; **P2** = Horizon parity users
will miss; **P3** = polish or rarely used. Items 21 to 27 come from a read-only review of the
production Horizon *Project* dashboard (all 22 panels, plus instance, volume, network and router
details).
(13 and 4 share the same floating-layer technique; do 13 first and reuse it in 4.)

---

## 1. Image name on the instance view for volume-booted instances

> ✅ **Done.** Nova reads use `compute 2.47` (`fetch::COMPUTE_MICROVERSION`); instances list joins
> Cinder volumes (4 calls). Boot volume = `root_device_name` match → `/dev/vda|sda|xvda|hda` → any
> bootable; name from `volume_image_metadata`. UI tag "from volume". Tests:
> `boot_from_volume_takes_the_image_from_the_boot_volume`.

**Goal.** Today the *Image Name* column shows "- (booted from volume)". Show the image the
boot volume was created from, like Horizon does.

**Implementation.**

- Nova returns `"image": ""` for boot-from-volume. The image is in Cinder:
  `volume.volume_image_metadata.image_name` (fallback `image_id` → Glance name).
- `fetch::instances`: add `volumes_raw(os)` to the existing `tokio::join!` (one extra call,
  not N+1). Find each server's **boot volume**: the attachment of
  `os-extended-volumes:volumes_attached` whose Cinder attachment `device` is the root device
  (`/dev/vda` / `/dev/sda`), or with microversion ≥ 2.3 `OS-EXT-SRV-ATTR:root_device_name`.
- Ask for compute microversion **2.47** on list/get (builder `.header("OpenStack-API-Version",
  "compute 2.47")`, available on every SDK `Request` builder). That also gives
  `locked` (≥ 2.9, needed by item 6), `root_device_name` and the embedded flavor (item 9;
  `mapping::flavor_of` already reads `original_name`).
- `mapping::instances(servers, flavors, images, volumes)`: new `Instance.image_source:
  Option<ImageRef { name, via_volume: bool }>`; UI shows the name plus a small "volume" tag.
- Tests: fixture with `"image": ""` + volume carrying `volume_image_metadata`.

## 2. Multi-step modal for complex creation (Instances, Networks)

> ✅ **Done** (checked in dry-run against Horizon, 2026-10-24). `Dialog::wizard(steps)` (step list
> with `*` / ✓ / !, Back/Next, submit enabled only when valid, steps that switch off),
> `Field::pick` / `pick_many` (*Allocated / Available* tables, `components/pick.rs`),
> `Field::yes_no`, `show_if` conditions, and `on_change` / `check` / `block` hooks. Launch
> Instance follows the production Horizon wizard (read 2026-10-24): 9 steps (Details, Source,
> Flavor, Networks, Network Ports, Security Groups, Key Pair, Configuration, Server Groups); boot
> sources Image / Instance Snapshot / Volume / Volume Snapshot; *Create New Volume* Yes by
> default; volume size raised to `ceil(max(size/1e9, min_disk))` when an image is allocated, never
> lowered, "must be at least N GB"; flavors too small for the image's `min_ram` (or its disk, when
> booting without a volume) greyed out with the reason; networks or ports required; customization
> script ≤ 16 KB, disk partition, config drive, description (compute 2.19). Create Network:
> Network → Subnet → Subnet Details. Launch images are queried like Horizon (public, community,
> shared-accepted, own: 24 here, without other projects' private images); Horizon listed 29, find
> the 5 extra once signed in to Horizon. `run_action` now sends JSON: the URL encoding dropped
> empty lists and broke e.g. a subnet without DNS servers. **Left out**: Scheduler Hints (item 91) and
> Metadata steps (item 25), *Create/Import Key Pair* buttons inside the Key Pair step, the
> quota-impact panel of the Flavor step, IPv6 address mode, host routes, MTU and AZ hints.

**Goal.** Horizon-like wizards: Launch Instance (Details · Source · Flavor · Networks ·
Security Groups · Key Pair · Server Groups) and Create Network (Network · Subnet · Subnet
Details), with a step sidebar, Back/Next and per-step validation.

**Implementation.**

- Extend `components::dialog::Dialog` with `steps: Vec<Step { title: String, fields:
  Vec<Field>, optional: bool }>`. Keep `fields` for single-page dialogs (a one-step wizard).
- `DialogView`: `current_step: RwSignal<usize>`; left column lists steps with ✓ / ! state;
  validation of `required && visible` runs per step on *Next* and for all steps on submit.
  The single `values` map and `build` closure stay as they are, so `ops.rs` and `OsAction`
  are untouched.
- Rich step bodies: allow `Kind::Table(Source)` — a selectable table (as Horizon's
  "Available / Allocated" lists) for flavors (with vCPU/RAM/disk columns and quota bars),
  images and networks; and a *summary* step rendering the dry-run preview before submitting.
- Port `ops::launch_dialog` and `ops::create_network_dialog` to steps; keep a test that
  builds the `OsAction` from the same `Values`.

## 3. `moonlight.conf` settings (OpenStack-style)

> ✅ **Done.** TOML with oslo semantics (`server/settings.rs`): sections `[keystone]`,
> `[session]`, `[writes]`, `[ui]` (the user-menu links of item 27), `[log]`;
> `deny_unknown_fields`, each file checked on its own so errors name it. `clap` takes repeatable
> `--config-file` / `--config-dir`; without them the **first** default file and `.conf.d`
> found are used (oslo's `_search_dirs`). Files, then directories sorted by name, then the
> `MOONLIGHT_*` variables (and `RUST_LOG`), deep-merged as `toml::Table`. `.env` support
> (`dotenvy`) was removed afterwards; the files read are logged, the cookie key never is (redacted
> `Debug`). `moonlight.conf.example`; tests for search order, alphabetical order, partial
> override, env precedence, unknown keys and invalid `[writes] mode`. Not done: `idle_minutes`
> and `[ui] default_language` (nothing uses them yet), and oslo's interleaving of files and
> directories in command-line order (files always come first).

**Goal.** Replace `.env` with config files like Nova/Neutron, layered so later files win.

**How OpenStack does it** (oslo.config): INI files; `--config-file` may be repeated and
`--config-dir` reads every `*.conf` in the directory **in alphabetical order**, after the
individual files; *later values always override earlier ones*. Defaults when nothing is
given (`find_config_files` / `find_config_dirs`): `~/.moonlight/moonlight.conf`,
`~/moonlight.conf`, `/etc/moonlight/moonlight.conf`, `/etc/moonlight.conf` and the matching
`moonlight.conf.d/` directories.

> Note: oslo.config files are **INI**, not TOML. Decision to take when starting: (a) TOML
> syntax with oslo semantics (sections map 1:1: `[DEFAULT]`, `[keystone]`, `[session]`,
> `[writes]`), parsed with the `toml` crate; or (b) INI for operator familiarity (`rust-ini`
> or `configparser`). The loader below is the same either way. Recommendation: TOML, as
> requested, with the oslo-style section layout.

**Implementation.**

- New `src/server/settings.rs`: `#[derive(Deserialize)] struct Settings { keystone: {
  url, default_domain, default_region }, session: { cookie_key, secure_cookies, idle_minutes },
  writes: { mode }, ui: { default_language }, log: { filter } }` with defaults.
- Resolution order (lowest → highest): built-in defaults → default paths above (in order) →
  each `--config-file` (in CLI order) → each `--config-dir/*.conf` sorted alphabetically →
  `MOONLIGHT_*` environment variables (for containers/secrets) → CLI flags.
- Merge **at the `toml::Value` level** (deep merge tables, scalars replaced) before
  deserialising, so a later file can override a single key.
- CLI via `clap` (`--config-file` repeatable, `--config-dir` repeatable). Keep `.env`
  support for one release with a deprecation warning.
- Log the files loaded (in order) at start-up; never log `cookie_key`.
- Ship `moonlight.conf.example`; tests for ordering (`10-base.conf` < `20-site.conf`),
  partial override, env precedence and invalid `writes.mode`.

## 4. Custom dropdown (no native `<select>`)

> ✅ **Done.** `components/select.rs::Combo` replaces every
> `Kind::Select`: combobox + listbox ARIA, search box from 8 options, ↑/↓/Home/End/Enter/Esc,
> type-ahead (also closed, like a native select), `position: fixed` popup that flips up,
> `data-value` on options. Esc closes the list, not the dialog. Header `<details>` menus
> still use their own styling.

**Goal.** A dropdown that matches the theme (header menus, dialogs, filters), searchable
for long lists (images, networks, flavors).

**Implementation.**

- `components/select.rs`: `Select { options: Signal<Vec<Choice>>, value: RwSignal<String>,
  placeholder, searchable, disabled }` and `MultiSelect` (chips).
- Follow the WAI-ARIA *combobox + listbox* pattern: `role="combobox"`, `aria-expanded`,
  `aria-activedescendant`; keyboard ↑/↓, Home/End, Enter, Esc, type-ahead; close on
  outside click (document listener registered on open, removed on close).
- Popover positioned under the trigger (flip upwards near the viewport bottom); render
  inside the modal so it scrolls with it.
- Replace `Kind::Select`/`Kind::Multi` rendering in `dialog.rs`, and reuse the same
  styling for the header `<details>` menus.
- Note from AGENTS.md: avoid focusing inputs during browser automation (1Password overlay);
  expose `data-value` on options so tests can pick by value.

## 5. Horizon feature parity: missing panels

> ✅ **Done.** Five slices; the leftovers moved to items 90 (Backups), 91 (Scheduler Hints) and 92
> (Template Generator). Slice 1, *Load Balancers* (read-only + delete): SDK feature
> `load_balancer`; Octavia discovered with the other services but not required to cache a
> connection. Panel under Network, gated by `Requires::Service("load-balancer")`; list
> filtered by `project_id` (admins see every project's). Detail tabs Overview (VIP with its
> floating IP, port, network, subnet) · Listeners · Pools · Members · Health Monitors, in two
> rounds of parallel GETs (members per pool via `JoinSet`); pure `mapping::load_balancer_detail`
> tested with Octavia-shaped JSON. `OsAction::LoadBalancerDelete { cascade }` (row menu, header,
> bulk; always cascades like octavia-dashboard), dry-run test. Request previews now show the
> query string (`?cascade=true`). Verified on production (dry-run, GET only): the panel lists
> (1 call, 0.48 s), but the current project has no load balancer, so the detail page is still
> unseen with real data.
>
> Slice 2, *Load Balancer writes*: the *Create Load Balancer* wizard (details, listener, pool,
> members, health monitor) sends one fully populated `POST /lbaas/loadbalancers`, so Octavia
> creates all or nothing; each step after the details can be switched off, the pool protocol
> follows the listener's, members are instance addresses (`ip@subnet`, one port and weight for
> all). Header menu: edit, associate / disassociate the VIP's floating IP, delete. Each tab
> has its create button and row actions (edit, delete) for listeners, pools, members and health
> monitors; validation in `model` (`Lb*Spec::check`, Octavia's rules). Listener and pool updates
> are JSON requests (they must send `null` to clear the default pool or the persistence).
> Dry-run tests assert every body. The rest (`TERMINATED_HTTPS` with Barbican, L7 policies,
> per-member ports, external members, VIPs on shared networks' subnets) moved to item 54. Next:
> Stacks.
>
> Slice 3, *Network QoS* and *Trunks*, both opt-in plugins (`qos`, `trunk`) that also need their
> Neutron extension. QoS: policies (own plus shared; shared ones of other projects read-only)
> with bandwidth-limit, DSCP-marking, minimum-bandwidth and minimum-packet-rate rules
> (`QosRuleSpec::body` keeps only each type's fields; valid DSCP marks and directions checked),
> and a *QoS Policy* field in *Create Router* (gateway, `qos-gateway-ip`) and *Allocate IP*
> (`qos-fip`). Trunks: list and detail, *Create Trunk* (parent port plus an optional first
> sub-port), edit, delete, add and remove sub-ports (`vlan` 1-4094 or `inherit`). The SDK has no
> trunk endpoints, so reads and writes go through `actions::JsonRequest` (now with query
> parameters; GET only in `fetch.rs`). Dry-run tests assert every body. Not yet: the QoS
> policy of networks and ports, and Horizon's multi-row sub-port step in *Create Trunk*.
>
> Slice 4, *Volume Groups* and *Group Snapshots* (Cinder generic volume groups), gated by
> `needs::VOLUME_GROUPS` (volume 3.27; core Cinder, not a plugin). Read: both lists (Horizon's
> `volume_groups` and `vg_snapshots` URLs), and detail pages with the group's volumes (volume
> 3.13 for `group_id`) and snapshots, or the snapshot's volume snapshots (3.14), in
> `pages/volume_groups.rs`. Writes, all typed SDK endpoints except the delete (`JsonRequest`:
> the SDK's `delete_313` has no ID in the path): *Create Group* (group type, zone, volume types
> by ID; `ChoiceSet::{GroupTypes, VolumeTypeIds}`), per row *Create Snapshot*, *Edit Group*,
> *Clone Group* (`create-from-src`), *Delete Group* (optional *Delete Volumes*); on the detail
> page also *Manage Volumes* (current volumes preselected, the save sends the difference as
> `add_volumes` / `remove_volumes`; `ChoiceSet::GroupVolumes` lists, per group, its volumes and
> the ones it can take) and *Remove Volumes from Group*; *Create Group* from a group snapshot.
> Dry-run tests assert every body (`actions::volume_group_writes`), dialog tests in `ops`. Not
> verified in the browser with real groups: on ttcp-dev the project has none; the
> lists load (4 calls · 0.26 s and 3 · 0.13 s) and *Create Group* lists the cloud's group types,
> zones and volume types. *Manage Volumes* is not offered on the list rows
> (the row doesn't know the volumes; Cinder's `list_volume` isn't in the SDK's list builder).
> Nothing is left on the item: Group Types (admin) is done in item 85, the *Scheduler Hints*
> launch step is item 91 and the Heat Template Generator item 92. DNS, Object Store, Shares and
> Container Infra moved to items 68 to 71.
>
> Slice 5, *Volume Backups*, the opt-in `backup` plugin (`Plugin::Backup`, `needs::BACKUP` =
> plugin plus the `block-storage` service). The catalog can't say whether `cinder-backup` runs
> (its `/os-services` is admin only), so the plugin is the real gate: it is off unless
> `[plugins] enabled` lists `backup`, which hides the panel and the volume menu entry and makes
> the server functions and `run_action` refuse. The repo's `moonlight.conf` (ttcp-dev, no
> backup service) does not list it. Read: Volumes › Backups (`/project/backups`, columns incl.
> volume, incremental) and detail (`BackupDetailPage`: failure reason, source snapshot,
> container), both polling while `creating` / `restoring` / `deleting`. Writes, typed SDK
> endpoints: *Create Volume Backup* (list header, volume picked; or the volume's menu, with
> *Force* preselected when attached; incremental), *Restore Backup* (new volume by name, or over
> a chosen volume), *Edit Backup* (volume 3.9), *Delete* (row and bulk). Dry-run tests assert
> every body (`actions::volume_backups_*`), plus mapper, dialog and nav gating tests. 501 tests
> pass, both clippy variants clean. Not verified in a browser (no backup-enabled cloud). The
> rest moved to item 90.
>
> **Plugins are opt-in** (`[plugins] enabled`, env `MOONLIGHT_PLUGINS`; none when unset):
> `model::Plugin` (`load-balancer`, `orchestration`), `Requires::Plugin` (checked even when
> detection failed), menu entries need the plugin *and* the service, and the server functions
> and `run_action` refuse a disabled plugin's calls. Unknown names stop start-up. Every new
> plugin panel (DNS, Object Store, Shares…) gets a `Plugin` variant.

**Goal.** Reach feature parity with Horizon's Project dashboard, including the panels that
Horizon plugins add when their service exists. Every panel is a module gated by item 19,
so a cloud without the service simply does not show it.

| Group           | Panel                                                         | Requires (item 19)               | SDK module (gtema 0.22)                                                                                |
| --------------- | ------------------------------------------------------------- | -------------------------------- | ------------------------------------------------------------------------------------------------------ |
| Compute         | Server Groups ✅ (exists; gate actions only)                   | Nova                             | `compute::v2::server_group`                                                                            |
| Volumes         | Backups                                                       | `volumev3` + `backup` service up | `block_storage::v3::backup`                                                                            |
| Volumes         | Groups, Group Snapshots, Group Types                          | `volumev3` ≥ 3.14                | `block_storage::v3::{group, group_snapshot, group_type}`                                               |
| Network         | Network Topology                                              | Neutron                          | see item 20                                                                                            |
| Network         | Trunks                                                        | Neutron ext `trunk`              | `network::v2::trunk`                                                                                   |
| Network         | Network QoS (policies, bandwidth/DSCP/min-bw rules)           | Neutron ext `qos`                | `network::v2::qos::{policy, …rule}`                                                                    |
| Network         | Load Balancers (listeners, pools, members, monitors)          | `load-balancer`                  | `load_balancer::v2::{loadbalancer, listener, pool, healthmonitor, l7policy}` (`load_balancer` feature) |
| Network         | DNS zones and record sets                                     | `dns` (Designate)                | item 68                                                                                                |
| Orchestration   | Stacks, Resource Types, Template Versions, Template Generator | `orchestration` (Heat)           | raw calls (item 62)                                                                                    |
| Object Store    | Containers and objects                                        | `object-store` (Swift)           | item 69                                                                                                |
| Share           | Shares, snapshots, share networks                             | `sharev2` (Manila)               | item 70                                                                                                |
| Key Manager     | Secrets, containers                                           | `key-manager` (Barbican)         | raw calls (item 55)                                                                                    |
| Container Infra | Clusters, cluster templates                                   | `container-infra` (Magnum)       | item 71                                                                                                |

Before starting, check each module name against the crate's `pub mod` lines (AGENTS.md §6).

**Seen on the production Horizon** (read-only review): Groups and Group Snapshots, Load
Balancers (columns Name, IP Address, AZ, Operating/Provisioning Status, Admin State), Trunks,
Network QoS, and Orchestration with four panels: Stacks (Launch, Preview, Check, Suspend,
Resume, Change Template, Delete; bulk Check/Suspend/Resume/Delete), Resource Types (131),
Template Versions (13) and the drag-and-drop Template Generator. **Not present**: DNS, Object
Store, Shares, Key Manager, Container Infra: built last, only for other clouds, each now its own
item (Key Manager 55, DNS 68, Object Store 69, Shares 70, Container Infra 71). Order:
Load Balancers → Stacks (+ Resource Types, Template Versions) → Groups → Trunks → QoS →
Template Generator (largest, least used).

**Implementation.** One module per row, each following the "read-only panel" recipe in AGENTS.md
first and the "write action" recipe second. Register it in the module registry (item 19) with its
`requires`. Load balancers: list with operating/provisioning status pills, detail with tabs
(Overview · Listeners · Pools · Members · Monitors); creation needs the wizard (item 2). Heat (now
item 62): stack list and detail (Topology · Overview · Resources · Events · Template), launch from a
template URL or file via the wizard. Raw calls go in `fetch.rs` (GET) and `actions.rs` (writes, with
dry-run tests) like the typed ones. Filter Neutron lists by `tenant_id` (admins see all projects).

**Settings that come with these panels** (moved from item 29): the `backup` plugin with
Volume Backups (`OPENSTACK_CINDER_FEATURES["enable_backup"]`, done as the `backup` plugin);
`[launch] enable_scheduler_hints` with a *Scheduler Hints* step in *Launch Instance* (item 91).
(Swift's `SWIFT_FILE_TRANSFER_CHUNK_SIZE`
moved to item 69.)

## 6. Availability-zone pills and lock icon (instances)

> ✅ **Done.** `widgets::{AzPill, az_colors, LockIcon}`; pills on instances (list/detail) and
> volumes. `Instance.locked` from 2.47; menus now show only Lock *or* Unlock.

**Goal.** Colour-coded AZ pills in the instance list/detail; lock/unlock icon like Horizon.

**Implementation.**

- `widgets::AzPill { name }`: colour picked deterministically from a fixed, colour-blind-safe
  palette of 8 (hash of the AZ name, e.g. FNV-1a → index), so `alh1` is always the same
  colour on every page; the text stays visible (never colour-only). Use it in instances,
  volumes, networks.
- `locked` requires compute microversion ≥ 2.9 (see item 1); add `Instance.locked: bool`
  (+ `locked_reason` with ≥ 2.73 if available). Show an inline SVG lock/unlock icon next to
  the name with `title`/`aria-label` ("Locked"/"Unlocked"), and make `ops::instance_items`
  receive `Some(locked)` in the list too (today it gets `None` and shows both actions).

## 7. Key pair generation

> ✅ **Done.** `OsAction::KeyPairGenerate { name }`: Ed25519 via `ssh-key` (server only), public
> key sent with `keypair/create_210` (`type: ssh`); with writes `on`, `ActionOutcome.secret`
> carries `name.pem` once (download box in the result dialog), never in dry-run. `Secret`'s
> `Debug` is redacted. RSA-4096 left out (heavy `rsa` dependency); add it if old images need
> it. **Not yet tried with writes `on`**: check the download on a test cloud.

**Goal.** "Create Key Pair" (generate) besides "Import Public Key".

**Implementation.**

- Nova removed server-side generation in microversion 2.92. Generate **on the Moonlight
  server**: `ssh-key` crate (`Algorithm::Ed25519`, optional RSA-4096), then import the public
  key with the existing `OsAction::KeyPairImport` path.
- New `OsAction::KeyPairGenerate { name, algorithm }`: in `on` mode the response carries the
  private key **once** (`ActionOutcome.secret: Option<String>`), never logged or cached; the
  dialog offers "Download name.pem" (Blob + `download` attribute) and warns it will not be
  shown again. In `dry-run` show the import request with a freshly generated public key and
  **no** private key.
- Tests: dry-run body contains `public_key` starting with `ssh-ed25519 `; private key never
  appears in previews or logs.

## 8. Image owner shows the project name

> ✅ **Done.** `fetch::project_names` = user's projects + Keystone project list when allowed
> (admins). Unknown owners show a short ID with the full ID on hover. Observation: as admin,
> Glance lists other projects' private images too (34 here); filtering like Horizon (own, public,
> shared and community) is a follow-up.

**Goal.** *Owner* column (today "Project"/"-") shows the owning project's name.

**Implementation.**

- Glance `owner` is a project ID. Resolve names with the user's projects
  (`os::projects`, already cached 5 min); for admins optionally `identity::v3::project::list`
  (cache 5 min). Unknown owners → short ID with the full ID in `title`.
- `mapping::images(raw, project_id, project_names: &HashMap<String,String>)` →
  `Image.owner_name: Option<String>`; keep `owned_by_project` for sorting and for the
  edit/delete permission in `ops::image_items`.

## 9. Flavor details popover

> ✅ **Done.** `widgets::FlavorPopover`, data from the embedded flavor (2.47 includes extra specs)
> or the flavor list. `position: fixed`, placed on hover/focus and flipped upwards near the
> bottom, so table scrolling does not clip it. No lazy extra-spec fetch was needed.

**Goal.** Hovering (or focusing) the flavor in the instance list shows vCPUs, RAM, root
disk, ephemeral, swap, RX/TX factor, public/private and extra specs.

**Implementation.**

- Data: `Instance.flavor: FlavorInfo` (already built by `mapping::flavor_of`) extended with
  `ephemeral_gb`, `swap_mb`, `extra_specs` (embedded with microversion ≥ 2.47, else from the
  flavors list already fetched; extra specs need `flavor::extra_spec::list` per distinct
  flavor — fetch lazily on first hover via a `get_flavor(id)` server fn and cache in the page).
- `widgets::Popover { trigger, content }`: CSS-positioned card shown on `:hover` and
  `:focus-within` (keyboard accessible, `role="tooltip"`, `aria-describedby`), small delay
  to avoid flicker, flips near the viewport edge.

## 10. ✅ Bulk "Delete xxxx" buttons per section

> ✅ **Done.** `DataTable` takes an optional `Select { key, picked }`: a checkbox column, rows
> whose menu offers no delete are disabled (images of other projects), and the header box
> selects every visible row (filter respected), with an indeterminate state. Picks of rows
> that vanish on refetch are dropped. `OsAction::Batch(Vec<(label, OsAction)>)` runs each
> item and keeps going after a failure; `ActionOutcome.results` reports one `ItemResult` per
> item, and the outcome view lists the failures. Batches are capped at `MAX_BATCH` (100), and
> cannot be empty or nested. `BulkButton` ("Delete Volumes (2)") plus `ops::bulk_delete` are on
> all ten list panels. Not done: the tables inside detail tabs (subnets, ports, rules,
> interfaces) still delete one row at a time.

**Goal.** Like Horizon: row checkboxes + a "Delete Instances / Volumes / Networks…" button in
the page header that deletes the selection after confirmation.

**Implementation.**

- `DataTable`: optional `selectable: Option<fn(&T) -> String>` (row key) → first column with
  checkboxes, header "select all visible" (respects the filter), selection in
  `RwSignal<HashSet<String>>`, exposed to the page through a callback/signal.
- `OsAction::Batch(Vec<OsAction>)`: `apply` runs each item; in dry-run the outcome lists all
  requests; in `on` continue on error and report per-item results
  (`ActionOutcome.results: Vec<ItemResult { label, ok, error }>`). Cap the batch size (e.g. 100).
- `ops.rs`: `bulk_delete(lang, label_key, items: Vec<(id, name)>, make: fn(String) -> OsAction)`
  → `Dialog::confirm` listing every selected name.
- Header button disabled when nothing is selected or `WriteMode::Off`; label with count
  ("Delete 3 Instances"). Apply to every section that has a single delete today.
- Tests: batch dry-run produces one DELETE per item, order preserved; `off` builds nothing.

---

## 11. Progress bar for instances with an ongoing task

> ✅ **Done.** `widgets::{is_busy, Busy, poll_while_busy}`; `i18n::task_state`. Bar under the
> status pill (list) and next to the title (detail); refetch every 5 s while busy (max 120
> rounds), "Updating…" next to the timing chip.

**Goal.** While an instance has a task in progress (`OS-EXT-STS:task_state` set:
`scheduling`, `spawning`, `rebooting`, `deleting`, `image_snapshot`, …) show an
**indeterminate** progress bar, like Horizon's animated status.

**Implementation.**

- Data already there: `Instance.task_state` (list and detail). Also treat transitional
  statuses (`BUILD`, `REBOOT`, `HARD_REBOOT`, `RESIZE`, `MIGRATING`) as "busy" when
  `task_state` is missing: `fn is_busy(&Instance) -> bool` in `widgets.rs` (unit-tested).
- `widgets::Busy { label }`: a thin bar under the status pill with a CSS keyframe sliding
  stripe (`@keyframes indeterminate`), `role="progressbar"` **without** `aria-valuenow`
  (= indeterminate for assistive tech) and `aria-label` = the localised task. Static stripe
  under `prefers-reduced-motion`.
- Localise task names (`i18n::task_state(lang, &str)`, fallback to title case like statuses).
- Auto-refresh (GET only): on the instances list and detail, when any row is busy, refetch
  every 5 s (`set_interval` in an `Effect`, cleared via `on_cleanup` when nothing is busy or
  the page unmounts); show "Updating…" next to the timing chip. Cap at 10 min.

## 12. Hide flavor extra specs

> ✅ **Done.** Field removed from `FlavorInfo`, mapping, popover, detail and i18n.

**Goal.** Do not show flavor extra specs in the instance flavor popover nor in the
instance detail *Specs* card (they are operator-internal).

**Implementation.** Remove the `extra_specs` block from `widgets::FlavorPopover` and from
`instance_detail::overview`. Keep `FlavorInfo.extra_specs` in the model only if an admin
view needs it later; otherwise drop the field, its mapping and the test assertion in
`embedded_flavor_keeps_details_and_finds_the_id_by_name`. Remove the now-unused i18n key
`ExtraSpecs` (the compiler will not flag unused keys; grep).

## 13. 🐞 FIX: row action menus clipped by the table

> ✅ **Done.** `dialog::place_menu` positions the open menu with `position: fixed` (right-aligned,
> flips up). `install_menu_dismissal` (from `Layout`) closes menus on outside click, resize and
> scroll (capture phase, ignoring scrolls inside the menu); `Esc` closes and refocuses the
> trigger. A shared `floating.rs` is still a good refactor when item 4 lands.

**Problem.** `.row-menu .menu-list` is `position: absolute` inside `.table-wrap`, which has
`overflow-x: auto`. That makes it a clipping container (overflow-y becomes `auto` too), so
the menu of the last rows is cut or scrolls inside the table.

**Implementation.**

- Reuse the technique of `FlavorPopover` (item 9): render the menu with `position: fixed`
  and compute coordinates from the trigger's `getBoundingClientRect()` when the
  `<details>` opens (`on:toggle`); right-align to the trigger, flip upwards when
  `rect.bottom + menuHeight > innerHeight`.
- Close on scroll/resize (`window` listeners added on open, removed on close) and on
  outside click / `Escape` (keyboard users), and return focus to the trigger.
- Better long-term: a shared `components/floating.rs` (`Floating { anchor, open, placement }`)
  used by row menus, header menus, the flavor popover and the custom dropdown (item 4).
- Check: last row of a long table, a table narrower than the menu, and the header
  `page-actions` menu on detail pages.

## 14. ✅ Friendly error page with a "back to safety" button

**Goal.** When an API call fails (region not available, endpoint missing, 403, 404,
OpenStack 5xx, timeouts), show a clear page instead of the raw error string, with a
button that always leads somewhere that works.

**Implementation.**

- Typed errors: replace stringly `ServerFnError::new(..)` with a serialisable
  `AppError { kind: ErrorKind, detail: String, service: Option<String> }`
  (`Unauthenticated | Forbidden | NotFound | ServiceUnavailable | RegionUnavailable |
  Timeout | OpenStack(status) | Internal`) implementing Leptos 0.8's `FromServerFnError`,
  so server functions return `Result<T, AppError>`. Map in one place
  (`server::errors::classify`): SDK `OpenStackError`/`ApiError` → HTTP status, catalog
  "endpoint not found" → `ServiceUnavailable`/`RegionUnavailable`, connect/timeouts → `Timeout`.
- `widgets::ErrorPage { error }` replacing `ErrorBox` for page-level failures: icon, localised
  title and explanation per kind, collapsible "Technical details" (the raw message, the
  request id if present), and actions:
  - **Back to safety** → `/project` (Overview) — always available;
  - **Retry** (refetch) for `Timeout`/5xx; **Sign in** for `Unauthenticated`.
- Region safety: if the session's region is not in the catalog any more, `get_session_info`
  falls back to the first available region and shows a notice.
- Wrap `<Outlet/>` in an `<ErrorBoundary>` so panics/unexpected errors also land there.
- Partial failures stay inline (e.g. one quota section failing on Overview), as today.

**Done.** `model::AppError`/`ErrorKind` (plus `Invalid` for validation errors) is the error
type of every server fn; `server::errors::classify` parses the SDK's error text (status,
`request-id`, ``Service `x` is not configured``), and `sfe()` uses it. `widgets::ErrorPage`
is what `render()` shows; *Retry* bumps `data_version`. The page only offers *Retry* and *Back
to safety* (a separate *Switch region* button was removed on request). `api::ctx` and
`get_session_info` fall back to the first catalog region (`os::fallback_region`) and the layout
shows a notice.

*A region that is down* (still in the catalog, but not answering): every read server fn runs
under `os::within(REQUEST_TIMEOUT = 20 s)` and Keystone calls are bounded too (the SDK's HTTP
client has no timeout). Version discovery is capped at 5 s per service, and a connection is
only cached when discovery succeeded, so the header still lists regions and the region
recovers by itself. For `Timeout`/`ServiceUnavailable`/`RegionUnavailable` with other regions
available, *Back to safety* switches to the first
other region of the same project before reloading the Overview. To try it locally, map one
region's endpoint hosts to `127.0.0.1` (fails fast) or `10.255.255.1` (hangs) in
`/etc/hosts`.

## 15. AZ pills: outline only

> ✅ **Done.** Transparent background, 1px border, 12-hue palette (`widgets::az_color`, FNV-1a). A
> test guarantees the production zones (alh1, mad1, mer1, nova) get distinct colours; extend it
> when new zones appear.

**Goal.** Availability-zone pills with a coloured border and text, no fill.

**Implementation.** In `widgets::AzPill` set `border-color` and `color` from `az_colors`
(foreground value) and `background: transparent`; CSS `.az-pill { border: 1px solid; }`.
The current foreground colours are dark enough (≥ 4.5:1 on white). Keep the deterministic
colour per zone and the visible text.

## 16. Copy-to-clipboard on detail views

> ✅ **Done.** `widgets::Copyable` (Clipboard API with `execCommand` fallback, `aria-live`
> "Copied"). Used for name, ID, project in every detail page, plus MAC, CIDR, fingerprint and the
> public key.

**Goal.** In detail pages (instances, volumes, snapshots, images, networks, subnets, ports,
routers, security groups, key pairs), the key fields of the *Information* card — **name,
ID, project ID** (also IP/MAC/CIDR where present, and the public key) — get a copy button.

**Implementation.**

- `widgets::Copyable { value, label }`: renders the value plus a small icon button
  (`aria-label` "Copy ID", `title`), using `navigator.clipboard.writeText` (web-sys features
  `Navigator`, `Clipboard`; available on `127.0.0.1`/HTTPS secure contexts). Fallback when
  unavailable: select the text in a hidden input and `document.execCommand("copy")`.
- Feedback: icon turns into a check for 1.5 s and an `aria-live="polite"` region says
  "Copied" (localised). No server call involved.
- Use it in `details.rs::Kv` via a `copy` prop (`<Kv label=K::Id copy=true>`) and in
  `instance_detail.rs`; for IDs in tables, consider copy-on-hover later.

## 17. Instances list: busy bar in the *Task* column

> ✅ **Done.** `instances::task_cell`: task name (or the transitional status when there is no
> task) with the bar under it; *Status* shows only the pill; the column sorts by task. Test:
> `task_label_prefers_the_task_then_a_transitional_status`.

**Goal.** In the instances list the indeterminate bar (item 11) sits under the status pill;
move it to the *Task* column, under the task name it describes. The *Status* column shows
only the pill.

**Implementation.**

- `pages/instances.rs`: split `status_cell` into the pill alone and a new `task_cell(i, l)`
  that renders `dash(task name)` plus `<Busy label=…/>` when `is_busy(..)`. When busy without
  a `task_state` (transitional status such as `BUILD`), show the localised status as the
  task text so the bar is never unlabelled.
- Use `task_cell` for the `K::Task` column; keep `.sort_text` on the task.
- Instance detail is unchanged (bar next to the title). Check `status_cell` callers with grep
  before changing its signature; adjust `.status-cell` CSS (stacked layout) for the new cell.

## 18. ✅ Dark mode

**Goal.** A dark theme that follows the OS (`prefers-color-scheme`) with a manual override
(Light / Dark / System) in the user menu, remembered like the language.

**Implementation.**

- `style/main.css` already defines tokens on `:root` (`--ink`, `--bg`, `--line`, status
  `--ok/-bg` …), but ~40 hex colours are still hard-coded in rules: replace them with
  tokens first (no visual change), then add the dark values under
  `@media (prefers-color-scheme: dark) { :root:not([data-theme="light"]) { … } }` and
  `:root[data-theme="dark"] { … }`. Set `color-scheme: light dark` so native controls and
  scrollbars follow.
- Override: an `ml_theme` cookie (`light|dark|system`), read on the server like `ml_lang`
  (`i18n::cookie_value`) and rendered as `data-theme` on `<html>` during SSR, so there is
  no flash and hydration matches. Menu entry next to the language switcher; i18n keys EN+ES.
- Check contrast (≥ 4.5:1 text) for status pills, AZ pill outlines (`widgets::az_color`
  returns fixed hues: add a dark-palette variant or use CSS variables per hue; extend the
  distinct-colour test), skeleton/busy animations, popovers, dialogs and the utility bar
  (`--utility` is already dark: keep it, adjust its border).
- Brand colours stay (primary `#0066ff`, lighten only if contrast on the dark background
  fails).

**Done.** Instead of two duplicated dark blocks, every token is `light-dark(light, dark)` on
`:root`, driven by `color-scheme` (`light dark`, forced by `[data-theme]`); lightningcss
transpiles it for older browsers. `--accent` (`#5c9dff` in dark) is the brand blue for text
and indicators, `--primary` stays for fills. `src/theme.rs` holds the `ml_theme` cookie and
`ThemeCtx`; `ThemeMenu` sits next to the language menu (header and login). AZ pills get a
(light, dark) pair per hue, with a WCAG contrast test.

## 19. ✅ Modules: panels shown by service availability

> ✅ **Done.** `os::capabilities` detects, per project and region and with GETs only, the
> catalog services, Neutron extension aliases (`GET /v2.0/extensions`) and the highest
> compute/volume microversions. Nova and Cinder report those in the version document's
> `version`, so they come from the discovered endpoint. The result is cached for 10 min (only
> when detection succeeded) and returned as `SessionInfo.capabilities`; the client keeps it in
> `Dialogs.caps`. `model::Requires` (`Service`, `NetExt`, `ComputeMv`, `VolumeMv`, `All`) has
> one pure, tested `met()`. Unknown capabilities fail open, so nothing is hidden by a
> detection hiccup. Nav panels and groups declare `requires`: Volumes needs `block-storage`
> (aliases included), Routers and Floating IPs need `router`, Security Groups need
> `security-group`, and Orchestration only shows where Heat exists. A direct URL to a hidden
> panel shows the *Service not available* page. Version-dependent actions live in
> `model::needs`: Rebuild (2.94), unshelve to a zone (2.77), upload to image (3.1), volume
> messages (3.3), static routes. A *Detected capabilities* card (versions, plugins, hidden
> panels, extensions; `lists::ModulesCard`) was on API Access and is now kept for the Admin
> dashboard. Production es-central-1: Nova ≤ 2.95, Cinder ≤ 3.70, 90
> extensions, and **no `extraroute-atomic`**: item 26's atomic route calls would have been
> rejected there. With plain `extraroute`, Moonlight now replaces the whole list
> (`RouterSetRoutes`). Still to do: `[modules]` overrides once item 3 exists, and gating
> future modules (LB, Trunks, Heat) as they are added in item 5.

**Goal.** Show a panel, detail tab or action only when the cloud and region support it, as
Horizon does: Load Balancers only with Octavia, Trunks only with the Neutron `trunk`
extension, Orchestration only with Heat, Cinder Groups only with a recent enough API.
New services become "modules" that switch on by themselves when the catalog has them.

**Implementation.**

- "Almost dynamic": modules are compiled in (Leptos routes are static) and **enabled at
  runtime**. No plugin loading or WASM splitting; cargo features per module can come later
  if the bundle grows.
- Capabilities, detected per scoped connection (project + region) and cached with it
  (moka, ~10 min), GET only:
  - services: catalog entries for the region (`load-balancer`, `orchestration`,
    `object-store`, `dns`, `sharev2`, `key-manager`, `container-infra`, …);
  - Neutron extensions: `GET /v2.0/extensions` aliases (`trunk`, `qos`, `router`,
    `port-security`, `dns-integration`, …);
  - max microversions from the version discovery that `os::discover` already does
    (compute, `volumev3`); optional `GET /os-services` for Cinder backup (admin only:
    treat 403 as "unknown" and show the panel).
  - Result: `model::Capabilities { services, network_extensions, compute_mv, volume_mv }`,
    returned by `get_session_info` so SSR and hydration agree.
- Registry: extend `nav::Panel` with `requires: Requires`, where `Requires` is
  `Always | Service(&str) | NetExt(&str) | VolumeMv(u16, u16) | All(&[Requires])`. One
  pure fn `Requires::met(&Capabilities) -> bool`, unit-tested with fixture capabilities.
  `nav.rs` hides groups whose panels are all hidden (Orchestration today is an empty,
  disabled group).
- Use the same check for detail tabs and `ops.rs` menu items (e.g. "Add to server group",
  "Create trunk" on a port, QoS policy field in network dialogs), and for Overview quota
  sections (load balancer quotas only with Octavia).
- Direct URL to a missing module: item 14's `ServiceUnavailable` page with "Back to safety".
- Override from `moonlight.conf` (item 3): `[modules] disabled = ["dns"]` to hide a module
  even when present, `enabled = [...]` to force it (e.g. a catalog entry missing in one
  region).
- Panel *Settings › Modules* (or the API Access page) lists detected modules and why each is
  on or off: easy to debug on a new cloud.

## 20. ✅ Network Topology (Topology and Graph tabs)

> ✅ **Re-checked (2026-11-03).** Real mouse and keyboard on the dev cloud, project admin2 (7
> external networks, no devices), not submitted: wheel zoom, drag pan, hover (node highlighted,
> the rest dimmed, popover with name, kind, status, CIDR), *Center Topology*, *Small*, *List*, the
> Graph tab and a click on a hovered node to its detail page, with no console panic (the disposed-
> signal crash that a JS `.click()` hid). Added a unit test with 12 networks and 130 servers
> (`a_project_with_over_a_hundred_instances_lays_out_quickly_and_in_bounds`: force layout bounded
> and finite, every device boxed, collapse shortens). Observed: *Small* labels are cut with an
> ellipsis at about 22 characters, not 8; the Graph canvas is 640 px tall, so on a short window
> its lower part is below the fold. Not verified, because the project has no devices and no
> Horizon tab was shared: devices and routers drawn on the cloud, *Toggle Network Collapse*
> against Horizon's, the side-by-side Horizon comparison, and a mock-served fixture testbed (the
> layout's pure functions have unit tests instead).
>
> 🔍 **Code review (2026-10-26).** Fixed: a device with several ports on one network (a router with
> an interface per IPv4 subnet) drew stacked wires with overlapping address labels; now
> `topo_layout::pairs` groups links per device and network and both tabs draw one line with all
> addresses (`Wire::links`). Wheel zoom is proportional to the distance
> (`topo_layout::wheel_factor`, pinch aware) instead of 1.2× per event, which jumped to the limit on
> a trackpad. *Toggle Labels* and a language change keep the zoom and pan (`KeptView`), and the
> readable 1:1 first view applies to every new canvas, not only before the first *Center Topology*.
> Canvas handlers use `try_` accessors, and the popover opens left of the pointer near the right
> edge. Tests: `two_ports_on_one_network_make_one_wire_with_both_links`,
> `wheel_zoom_is_proportional_to_the_distance`. Not yet checked in the browser (extension not
> connected); the rest of the list above is still open.
>
> ✅ **Done.** `get_topology` → `fetch::topology` (8 parallel GETs, Neutron lists filtered by
> `tenant_id`) → pure `mapping::topology`; router gateways come from `external_gateway_info`,
> because their port belongs to no project. Geometry is pure and tested in
> `components::topo_layout` (columns, collapse packing, Fruchterman–Reingold with a quadratic
> pull to the centre, `viewBox` zoom and pan). `pages/topology.rs` draws both tabs with the same
> SVG nodes: network colours come from the AZ palette, and the first view is 1:1 when fitting
> everything would shrink the text below 80 %. *Center Topology* fits all. Wheel zoom works
> without `undelegated` because Leptos' `delegation` feature is off.

**Goal.** Horizon's *Network › Network Topology*: a **Topology** tab (networks as vertical
bars, routers and instances as boxes connected to the networks they have ports on) and a
**Graph** tab (force-directed graph of the same nodes). Nodes link to their detail pages.

**Implementation.**

- Data: one `get_topology` server fn; `fetch::topology` runs the lists already used
  elsewhere in parallel (networks, subnets, routers, ports, servers, floating IPs), GET only,
  filtered by `tenant_id` like the other Neutron lists.
- Pure `mapping::topology(...) -> Topology { networks, routers, servers, links }`, where a
  link is a port (`device_owner` `network:router_interface*`, `network:router_gateway`,
  `compute:*`) with its fixed IPs. Unit-test with API-shaped JSON, including a router
  gateway on an external network, a server on two networks and a port with no device.
- Topology tab: inline SVG rendered by Leptos (no JS library). External networks first, then
  networks sorted by name; devices placed between the networks they connect; status
  colour on each node; pan with drag and zoom with the wheel via `viewBox`. Options as in
  Horizon: collapse networks, show labels.
- Graph tab: a small deterministic force layout written in Rust (Fruchterman–Reingold, fixed
  seed, ~300 iterations, run on the client), so SSR shows a placeholder and the layout is
  stable between reloads. Same SVG node components as the Topology tab.
- Interaction: hover highlights a node and its links; click opens the detail page; a
  popover shows name, status, IPs. Keyboard: nodes are links in tab order. Text fallback:
  a "List" toggle showing the same data as a table (accessibility and huge projects).
- Colours from the CSS tokens (item 18) so it works in dark mode.
- Horizon's toolbar, to match: *Small / Normal* node size, *Toggle Labels*, *Toggle Network
  Collapse*, *Center Topology*, and *Launch Instance*, *Create Network*, *Create Router*
  buttons (reuse the existing dialogs in `ops.rs`).

## 21. ✅ Instance actions parity

> ✅ **Done.** The menu comes from a pure, tested `ops::allowed(status, locked, busy) -> Vec<Op>`
> in Horizon's order: Confirm/Revert first while `VERIFY_RESIZE`, Unshelve only when
> `SHELVED*`, Unrescue only in `RESCUE`, and only Edit, (Un)lock and Delete while a task runs.
> There are 11 new `OsAction`s, each with a dry-run test: resize, confirm/revert, rebuild
> (`rebuild_294`, so volume-backed servers work too; the SDK sends the microversion), shelve,
> unshelve (with an AZ via `unshelve_277`), rescue/unrescue (the `adminPass` comes back as a
> one-time `Secret` of kind `Password`), attach/detach interface, and port security groups.
> Associating a floating IP from the instance either picks a free IP or allocates one with
> `port_id`, so Neutron associates it in the same request. *Launch* / *Launch as Instance*
> open the wizard preset on image, volume and snapshot rows. The Instances header gets a split
> button (Start / Shut Off / Soft Reboot) over the selection, using `OsAction::Batch`, and the
> Interfaces tab has a Detach action per row. The dialog engine gained `Source::Of(set, owner)`
> (the choices whose first cell is the owner ID, e.g. one instance's ports). Choices that are
> preselected or preset by the caller now run `on_change`, which fixed the port's groups not
> being prefilled. Bulk Start/Stop doesn't filter by status: Nova rejects the wrong ones, and
> the batch reports them per item.

**Goal.** Horizon's instance menu has 23 actions; Moonlight has 13 (start, shut off, soft/hard
reboot, pause, suspend, lock, their inverses, edit, snapshot, attach volume, delete). Add the
missing ones, in this order:

| Action                                           | Nova / Neutron call                       | Notes                                                                                                            |
| ------------------------------------------------ | ----------------------------------------- | ---------------------------------------------------------------------------------------------------------------- |
| Associate Floating IP (from the instance)        | Neutron FIP update `port_id`              | Reuse `FloatingIpAssociate`; pick an existing FIP or allocate one; choose the port when the instance has several |
| Attach / Detach Interface                        | `os-interface` POST / DELETE              | Network or existing port, optional fixed IP; detach from the *Interfaces* tab too                                |
| Edit Security Groups / Edit Port Security Groups | Neutron port update `security_groups`     | Per port, like Horizon's newer form; Nova `addSecurityGroup` only as fallback                                    |
| Resize, then Confirm / Revert                    | `resize`, `confirmResize`, `revertResize` | Status `VERIFY_RESIZE` shows Confirm/Revert first in the menu                                                    |
| Rebuild                                          | `rebuild`                                 | Image picker; boot-from-volume needs compute ≥ 2.93, else hide                                                   |
| Shelve / Unshelve                                | `shelve`, `unshelve`                      | Unshelve with optional AZ (≥ 2.77)                                                                               |
| Rescue / Unrescue                                | `rescue`, `unrescue`                      | Nova returns `adminPass`: show it once, never log it (as item 7)                                                 |
| Launch from Image / Volume / Snapshot rows       | `launch_dialog` with a preset source      | Horizon's *Launch* and *Launch as Instance*                                                                      |
| Bulk Start / Shut Off / Soft Reboot              | `OsAction::Batch` (item 10)               | Header "More Actions" in Horizon                                                                                 |

**Implementation.** One `OsAction` variant per row with a dry-run test (AGENTS.md "write
action" recipe); show only the actions valid for the current status and lock state (Horizon
hides Unshelve unless `SHELVED*`, Confirm/Revert unless `VERIFY_RESIZE`, …), with a pure,
tested `fn allowed(&Instance) -> Vec<Op>`. Console and Log (tabs already present, disabled)
are item 31: they are POSTs, so they need an explicit allow-list decision (AGENTS.md §1.3)
before they can be enabled.

## 22. ✅ Volume actions parity

> ✅ **Done.** Four new `OsAction`s with dry-run tests: `VolumeRetype` (`os-retype`, migration
> policy `never` / `on-demand`, rejects the current type), `VolumeUploadImage`
> (`os-volume_upload_image`, volume API 3.1, `container_format: bare`, *Force* only when
> attached), `VolumeTransferCreate` and `VolumeTransferAccept` (legacy `os-volume-transfer`,
> which works on every v3). The transfer ID and `auth_key` come back as a one-time `Secret` of
> kind `Transfer`. *Accept Transfer* is on the Volumes header. The menu follows Horizon:
> retype and upload for `available` / `in-use`, transfer only for `available`, and Detach per
> attachment (already there). The volume detail page lists Cinder's user messages for the
> volume (`GET /messages`, 3.3, filtered by `resource_uuid` in a pure mapper). A failure is
> logged and leaves the list empty. *Launch as Instance* and snapshot rows came with item 21.
> Still open: *Group* / *Group Snapshot* columns (need item 19). Cancelling pending transfers
> came with item 151.

**Goal.** Horizon's volume menu has 10 actions plus *Accept Transfer*; Moonlight has 5 (edit,
extend, snapshot, attach, delete). The volume detail also has *Snapshots* and *Messages* tabs.

**Implementation.**

- *Change Volume Type*: `os-retype { new_type, migration_policy: never | on-demand }`.
- *Upload to Image*: `os-volume_upload_image { image_name, disk_format, container_format,
  force }`; link the new image when done.
- *Manage Attachments*: list attachments with a Detach button (reuse `ServerDetachVolume`)
  next to the existing Attach.
- *Launch as Instance*: see item 21.
- *Create Transfer* / *Accept Transfer* (header): `os-volume-transfer`; the `auth_key` is a
  secret shown once, never logged (as item 7). Lower priority inside this item.
- Detail tabs: *Snapshots* (snapshots filtered by `volume_id`, GET) and *Messages*
  (`GET /v3/messages?resource_uuid=…`, volume ≥ 3.3): Cinder's user-facing error messages,
  very useful when a volume ends in `error`.
- Snapshot rows: *Launch as Instance* and *Create Volume* from the snapshot.
- Columns: *Group* on volumes, *Group Snapshot* on snapshots, only when item 19 says Cinder
  groups are available.

## 23. Overview usage summary

> ✅ **Done.** `fetch::usage` (GET `os-simple-tenant-usage`, compute 2.47, marker paging up to
> 10 × 1000); `model::{usage_range, UsageSummary}` with totals summed per server and
> `csv()`; GET form with `?start=&end=` (default: this month, UTC); `i18n::decimal`. Tests:
> range validation, totals, CSV quoting, mapper.

**Goal.** Horizon's Overview has, under the quota charts, a *Usage Summary*: a From/To date
range, totals (active instances, RAM, VCPU-hours, GB-hours) and a table per instance (Name,
VCPUs, Disk, RAM, Age), plus *Download CSV Summary*.

**Implementation.** `compute::v2::simple_tenant_usage` (GET, paged with `marker` from 2.40)
for the session project; default range: current month. Pure mapper with a test; dates as
`<input type="date">`. The CSV is built in the browser from the same data (Blob + `download`
attribute), no extra server call. Localised number and date formats (`Lang::EsEs`).

## 24. API Access: credentials and downloads

> ✅ **Done.** `get_credentials` (session only, no Keystone call); `model::Credentials::{openrc,
> clouds_yaml}` (shell/YAML quoting, no password; tested); *View Credentials* card with copy
> buttons; downloads are `data:` links (`widgets::data_url`), no extra request.

**Goal.** Horizon's API Access has *View Credentials* and *Download OpenStack RC File* /
*OpenStack clouds.yaml File*. Moonlight only shows the endpoint table.

**Implementation.** All generated from the session, **without any secret**: *View
Credentials* shows user name and ID, project name and ID, auth URL and region (with
`Copyable`, item 16). `openrc` (v3) prompts for the password with `read -sr` like Horizon's;
`clouds.yaml` has no `password` key. Both are plain-text downloads from a GET server fn (or
built in the browser). Tests: neither file ever contains a token or password.

## 25. Metadata editor

> 🔗 **Issue:** [#1]
>
> ✅ **Done.** *Update Metadata* is
> in the row menu and detail header of instances (`Op::UpdateMetadata`, after *Edit
> Instance*, not while a task runs), volumes and snapshots (before *Delete*), and images the
> project owns (after *Edit Image*; `os_glance_*` properties are hidden, as Glance manages
> them). The dialog engine has `Field::key_values` (`Kind::KeyValue`, rows in their own
> signals so typing keeps focus; the value is a JSON list read with `Values::pairs`). The list
> rows now carry the data (`Instance.metadata`, `Volume.metadata`, `Snapshot.metadata`,
> `Image.properties`, from the list responses, no extra calls). `model::validate_metadata`
> (trim, no empty or repeated keys, 255 characters) runs in the dialog and on the server;
> unchanged metadata is not submitted. Writes: `ServerSetMetadata`, `VolumeSetMetadata`,
> `SnapshotSetMetadata` replace everything (`PUT …/metadata`); `ImageSetProperties` sends a
> JSON-Patch built by `model::metadata_changes` (`add` / `remove`, keys escaped as JSON
> Pointers, Glance core keys refused). Tests: 2 in `model`, 1 dry-run in `actions` (exact paths
> and bodies, bad input), 1 in `ops` (prefill, nothing changed, image add/remove). 217 tests
> pass, clippy clean on both targets. Browser (dev cloud, writes `on`, not submitted): the
> dialog opens on `gengar`, rows are added, filled and removed. Catalog
> slice (read-only): `fetch::metadata_options` lists `GET /v2/metadefs/namespaces?resource_types=…`
> (`metadef_pages`, shared with Admin › Metadata Definitions) and then each namespace's
> `?resource_type=…`, [`FAN_OUT`] at a time; `mapping::metadef_options` types the properties
> (`MetadataOption`: title, enum, default, integer/number/boolean). Glance already prefixes the
> property names in that response, so the mapper must not apply `prefix` again (ttcp-dev showed
> `CIM_PASD_CIM_PASD_…`). Server fn `list_metadata_options` (any member; only the six types in
> `METADATA_RESOURCE_TYPES`). `Field::catalog(type)` turns `KeyValueRows` into an *Add from
> catalog…* select grouped by namespace (keys already in the rows are hidden), with a `<select>`
> value for enums and booleans and a number input for integer/number properties. Wired in *Update
> Metadata* of instances, volumes, snapshots, images, flavors (extra specs) and host aggregates, and
> in Create Image's *Metadata* step. If the catalog fails or is empty the editor stays plain.
> 492 tests pass (1 new, in `mapping`), clippy clean on both targets. Browser (ttcp-dev, volume
> dialog, not submitted): the picker lists 51 properties in 9 namespaces; after the prefix fix, an
> image's dialog lists 57 with undoubled keys (`hw_cpu_policy` adds a select preset to `shared`).
> The picker is the shared `Combo` in `multi` mode (search box, ticks stay while open,
> an *Add (n)* footer adds them all at once), next to an *Add custom +* button of the same
> height. Row signals are created under the editor's `Owner` (the combo's owner is disposed on
> close; it panicked before). Browser (not submitted): filter `cpu`, tick two, *Add (2)* adds both
> rows, added keys leave the list. Leftovers done: Create Image's picker skips the keys with their
> own fields (`Field::catalog_skip(&IMAGE_FIELD_PROPS)`); `os_glance_*` and the new `[images]
> reserved_properties` (`ImagePrefs`, documented in CONFIGURATION.md and `moonlight.conf.example`)
> are hidden from image *Update Metadata* and from the picker, and `run_action` refuses to write
> them (`OsAction::image_property_keys`, `model::is_reserved_image_key`); namespace `objects` are
> offered as `Object › Property` (`mapping::metadef_options`, keys deduplicated). Browser (Create
> Image, not submitted): 104 suggestions, none of the four dedicated keys, no `os_glance_*`,
> objects such as `sw_database_cassandra_admin` present. 495 tests pass, clippy clean on both
> targets. Decided to leave it so: *Update Metadata* stays on images the project owns; a Glance
> 403 shows "no permission" (`MetadataForbidden`). *Update Metadata* on images
> other projects own moved to item 35 (it needs the same role setting as *Edit Image*).

**Goal.** Horizon's *Update Metadata* on instances, images, volumes and snapshots: a two-column
editor (available namespaces from the Glance metadata catalog / existing metadata).

**Implementation.** Start with a simple key/value editor (`Field::kv` in the dialog engine)
and one `OsAction` per resource (Nova server metadata PUT, Glance JSON-Patch properties,
Cinder volume/snapshot metadata PUT), each with a dry-run test. Then, optionally, suggestions
from `GET /v2/metadefs/namespaces` filtered by resource type, like Horizon.

**Setting that comes with the catalog** (moved from item 29): `[images] reserved_properties`
(`IMAGE_RESERVED_CUSTOM_PROPERTIES`), keys the image metadata editor hides and never sends.

**Notes for the catalog discussion** (left by item 45's session, 2026-11-03).

- **Where it plugs in.** *Create Image* is now a wizard (`ops::create_image_form`) whose second
  step, *Metadata*, is just `Field::key_values("metadata")` (`Step::new(tr(K::Metadata),
  &["metadata"])`). The catalog picker replaces or wraps that field; the dialog's `build` already
  reads it with `Values::pairs` and `validate_metadata`. *Update Metadata* (`ops::pairs_item`) uses
  the same field for instances, volumes, snapshots and images, so one new field kind serves all.
- **Overlap to decide.** *Create* and *Edit Image* keep `description`, `architecture`,
  `kernel_id` and `ramdisk_id` as custom properties (`IMAGE_FIELD_PROPS`) and refuse a repeated
  key ("repeated key"). A catalog namespace that offers `architecture` or `hw_*` properties would
  clash with the dedicated fields: hide those keys in the picker, or merge them.
- **Horizon's behaviour** to match: two columns (*Available Metadata* from the namespaces, *Existing
  Metadata* with values), filtered by resource type (`OS::Glance::Image`, `OS::Nova::Server`,
  `OS::Cinder::Volume`, `OS::Cinder::Snapshot`), typed inputs (enums as selects, integers,
  booleans), and namespace `properties_target` / `prefix` applied to the key.
- **Calls.** Reads only (`GET /v2/metadefs/namespaces?resource_types=…`, then each namespace's
  properties): fetch them when the step opens, through `fetch::Bounded` (AGENTS.md §6: never fan out
  one call per namespace unbounded), with a `ChoiceSet` or a dedicated loader. No SDK check yet
  that `image::v2::metadef` has what is needed; read the module's `pub mod` lines first.
- **Layout.** The wizard's first step fits a 729 px window (648 px); the metadata step has the
  room. If the picker needs more width, `Dialog::fixed_size` is available.
- **`os_glance_*` keys** (`os_glance_failed_import`, …) are Glance's, not custom: `Image::properties`
  still lists them (`is_image_core_key` does not know the prefix), while *Update Metadata* hides
  them. The picker and `[images] reserved_properties` should treat the prefix as reserved too.

## 26. Router static routes

> ✅ **Done.** `OsAction::{RouterAddRoute, RouterRemoveRoute}` → `add_extraroutes` /
> `remove_extraroutes` (only the changed route); `model::validate_route` on the server and in
> the dialog; *Add Static Route* button and per-row delete in the tab. Dry-run tests assert
> both bodies. Uses the `extraroute-atomic` extension unconditionally: gate it with item 19.

**Goal.** The *Static Routes* tab exists (read-only); Horizon also has *Add Static Route* and
delete per route.

**Implementation.** With the `extraroute-atomic` extension (item 19):
`add_extraroutes` / `remove_extraroutes` (PUT, only the routes changed); otherwise update the
whole `routes` list on the router. Validate the destination CIDR and the next hop (inside one
of the router's subnets) before building the request; dry-run tests for both paths.

## 27. ✅ Small parity gaps

> ✅ **Done (2026-10-26).** Large projects: measured, paging not needed yet. Server-rendered
> pages fetched from the dev server on ttcp-dev (GET only), rows and server time per list:
> *pokemon* instances 5 (4 API, 0.72 s), volumes 6 (0.17 s), images 27 (0.29 s), networks 7
> (0.21 s), routers 3, security groups 3, topology 8 API in 0.73 s; *admin2* images 31
> (0.27 s), networks 7, everything else 0–1 rows; every page under 0.8 s. That is far below
> the ~1000-row threshold, so `limit`/`marker` paging and server-side instance filters moved
> to *Also pending*, to start when a project gets near it. The production cloud's largest
> project was not measured (the repo config points at ttcp-dev): measure it there before
> reopening. Image upload stays item 45.
>
> ✅ **Partly done (earlier).** Floating IPs show *Description*, *DNS Name*, *DNS Domain* (`-` when
> empty; the DNS ones only with the `dns-integration` extension, via `Col::requires` and
> `table::available`, tested). *Help* and *Change Password* in the user menu
> come from `[ui] help_url` / `change_password_url` (item 3; http(s) only, hidden when
> unset). Left: the two points below.

- Large projects: Horizon pages lists 20 at a time and filters instances server-side (IPv4,
  IPv6, image, flavor, *Changes Since*). Moonlight loads everything and filters in the
  browser, which is better while lists are small; measure with the largest project and add
  `limit`/`marker` paging plus server-side filters only past ~1000 rows.
- Image upload (*Create Image* in Horizon) is item 45; it needs streaming
  through the server and a size limit, so keep it separate.

## 28. Modal sizes fitted to their content

> ✅ **Done.** `DialogSize { Small, Medium, Large }` → `.modal.s` (460px), `.m` (620px), `.l`
> (1040px). `Dialog::size()` (pure, tested) picks `Large` for wizards, `Small` for
> confirmations and forms of up to three fields with no text area, checkbox list or picker,
> `Medium` otherwise; `.sized(…)` overrides it. The blank space came from `.wizard-pane`'s
> `min-height: 380px`, which every form had; it now only applies inside wizards. Results
> (dry-run request preview) open at least `Medium`. Measured: *Allocate IP* 620×537 → 460×297,
> *Create Snapshot* and *Attach Volume* 460×220, *Delete Volume* 460×312, *Create Volume* (9
> fields) 620×653, *Launch Instance* 1040×512.

**Goal.** Every dialog opens at `max-width: 620px` (`.modal`), so short forms such as *Allocate
IP* (two fields) leave a lot of blank space, while the wizard uses `.modal.wide` (1040px).
Size each dialog to what it holds.

**Implementation.** A `size: DialogSize { Small, Medium, Large }` on `Dialog` (default
`Medium`), mapped to classes `.modal.s` (~440px), `.modal.m` (620px) and `.modal.l` (wizard,
1040px). Pick it automatically in one pure, tested function: `Large` when the dialog has
`steps`, `Small` for confirmations and forms of up to ~3 short fields (no `area`/`multi`),
`Medium` otherwise; allow `.size(…)` to override it. Check that nothing reserves height
(`min-height` only on `.wizard-pane`) and that the request preview of dry-run still fits
(wraps or scrolls inside the body). Verify on phone width: every size stays `width: 100%`.

## 29. Horizon settings parity in `moonlight.conf`

> ✅ **Done (first batch; the rest moved, see below).** Reviewed against Horizon's settings
> reference (Rocky). Defaults live
> once, in `src/prefs.rs` (browser-side) and `server/settings.rs` (server-side); where Moonlight
> already behaved a certain way that stays the default, otherwise Horizon's. Tests: a file with
> only `[keystone] url` gets every default, an empty section equals a missing one, each invalid
> value stops start-up, and the shipped `moonlight.conf.example` must stay valid.
>
> - `[keystone] interface`; `[tls] ca_file`, `verify` (into the SDK's `CloudConfig`).
> - `[session] timeout_minutes` (absolute, from sign-in; cookie `max_age` follows),
>   `token_margin_seconds`, `password_expiry_warning_days` (banner; Keystone's
>   `password_expires_at` kept in the session; old cookies still decode).
> - `[login] domain_choices` / `domain_hidden` (also enforced by `login`),
>   `password_autocomplete`, `password_reveal`, `message_file`; served by `get_login_prefs`.
> - `[ui] bug_url`, `default_theme`, `default_language`, `poll_interval_ms`.
> - `[launch]` create_volume, config_drive, `disable_*` sources (a row's own source stays for
>   *Launch as Instance*), requires_keypair, can_set_password (new `Kind::Password`; `adminPass`
>   masked in previews), flavor_sort / flavor_sort_reverse (sorted on the server).
> - `[network]` default_dns_nameservers, enable_ipv6, fip_topology_check (ports on networks a
>   gateway router reaches), allowed_private_subnet_cidr (dialog check and `run_action`).
> - `[images]` disk_formats (Upload to Image keeps Cinder's), default_visibility (now sent by
>   *Upload to Image*, volume API 3.1).
> - `[api_access]` clouds_yaml_name / clouds_yaml_profile; downloads use `[keystone] interface`.
> - `[log] client_ip_header` (sign-in and write logs); `X-Frame-Options: DENY` and
>   `frame-ancestors 'none'` on every response (`DISALLOW_IFRAME_EMBED`, not configurable).

**Moved to the features that need them** (2026-10-26, so item 29 can close): paging settings to
*Also pending* (paging), image upload settings to item 45, the `backup` plugin, scheduler hints
and Swift's chunk size to item 5, `IMAGE_RESERVED_CUSTOM_PROPERTIES` to item 25, `POLICY_*` to
item 35, the Keystone admin settings to item 57, `WEBSSO_*`, `AVAILABLE_REGIONS`, `WEBROOT` and
the Admin dashboard's settings to *Also pending*. Each one is added with its feature, documented
in `CONFIGURATION.md` and `moonlight.conf.example`. Since then: `[session] public_url` (item 48).

**Not needed** (Django/AngularJS internals, or fixed by design): `ALLOWED_HOSTS`, `STATIC_*`,
`TEMPLATES` and loaders, `ADD_INSTALLED_APPS`, `NG_TEMPLATE_CACHE_AGE`, `js_files`,
`angular_modules`, `exceptions`, `REST_API_REQUIRED_SETTINGS`, `THEME_COLLECTION_DIR`,
`SELECTABLE_THEMES`, `LAUNCH_INSTANCE_LEGACY_ENABLED` / `NG_ENABLED`, `AUTHENTICATION_PLUGINS` /
`URLS`, `POLICY_CHECK_FUNCTION`, `ENABLE_CLIENT_TOKEN` (the token never reaches the browser),
`OPENSTACK_TOKEN_HASH_ALGORITHM`, `TOKEN_DELETION_DISABLED`, `ajax_queue_limit`,
`auto_fade_alerts`, `modal_backdrop`, `DROPDOWN_MAX_ITEMS`, `password_validator`, `user_home`,
`IMAGE_CUSTOM_PROPERTY_TITLES`, `IMAGES_LIST_FILTER_TENANTS`, `OPENSTACK_ENABLE_PASSWORD_RETRIEVE`,
`can_set_mount_point`, `OPENSTACK_INSTANCE_RETRIEVE_IP_ADDRESSES`, `enable_auto_allocated_network`,
`OPENSTACK_PROFILER`. Already equivalent: URL/domain/region, `SECRET_KEY`, `help_url`, logging,
plugin "enabled" files, `OPENSTACK_API_VERSIONS` and Neutron/Nova feature switches (detected,
item 19), themes, `OPERATION_LOG_*` (every write is logged), `OVERVIEW_DAYS_RANGE`.

## 30. *Enable SNAT* checkbox in *Edit Router*

> ✅ **Done.** `RouterRow` gained `external_network_id` and `snat` (moved from `RouterDetail`),
> filled by `mapping::routers` (tested: no key, `false`, `null` gateway, unknown network).
> `OsAction::RouterUpdate` takes `snat: Option<(network_id, bool)>` and then also sends
> `external_gateway_info: {network_id, enable_snat}`; `ops::router_items` adds the checkbox
> under *Enable Admin State* only for routers with a gateway, and sends it only when the value
> changed (dry-run tests: rename body unchanged, SNAT off). Gated by
> `needs::SNAT = ext-gw-mode + AnyRole(["admin"])`: `Capabilities.roles` holds the scoped
> token's role names (Keystone already adds implied roles), checked by the new
> `Requires::AnyRole` (tested). Neutron's policy can't be read through the API, so the role
> list mirrors its default; the server still answers 403 when a custom policy disagrees.
> Clippy clean on both targets, 208 tests pass. Browser (dev cloud, 2026-10-25): hidden for
> `admin2`, whose only role on *pokemon* is `power_user`, while `ext-gw-mode` is detected; so
> the gate works. Left: a `moonlight.conf` override of the roles for clouds with a custom
> policy (item 35), and confirming on a real cloud that a SNAT-only update keeps the
> gateway's fixed IPs and QoS policy.

**Goal.** *Edit Router* (row menu on Routers and the router detail header) shows *Name* and
*Enable Admin State*. Add an *Enable SNAT* checkbox right under *Enable Admin State*,
preselected with the router's current `external_gateway_info.enable_snat`, so operators can
turn source NAT on or off without recreating the gateway. Horizon offers the same switch in
*Set Gateway* (only with the `ext-gw-mode` extension and when policy
`update_router:external_gateway_info:enable_snat` allows it, admin-only by default).

**Implementation.**

- Model: `RouterRow` (`model.rs`) only has `external_network` as a display name; add
  `external_network_id: Option<String>` and `snat: Option<bool>` and fill them in the router
  list mapper (`server/mapping.rs`, next to `external_network`, reading `network_id` and
  `enable_snat`); extend its test with a gateway that has `enable_snat: false` and one without
  the key. The detail page builds the same `RouterRow` for `ops::router_items`
  (`pages/details.rs`), so fill it there too (`RouterDetail.snat` already exists).
- Write: extend `OsAction::RouterUpdate` with `snat: Option<bool>`. In
  `server/actions.rs::apply`, when it is `Some`, also send
  `external_gateway_info: {network_id, enable_snat}` through `router::set`
  (`ExternalGatewayInfoBuilder::enable_snat`); Neutron needs `network_id` in that dict, so
  carry the gateway network ID in the action (or a separate `RouterSetSnat { id, network_id,
  snat }` variant if that reads cleaner). Send it only when the value changed, so a plain
  rename keeps today's body. Dry-run tests: rename only (no gateway key), SNAT off (exact
  body with `network_id` and `enable_snat: false`).
- UI (`components/ops.rs::router_items`): `Field::check("snat", K::EnableSnat, current)` after
  `admin_up`, only when the router has a gateway; new i18n key *Enable SNAT* / *Habilitar
  SNAT*.
- Gating: `needs::SNAT = Requires::NetExt("ext-gw-mode")` checked with `caps()`.
- Open question: the default Neutron policy rejects `enable_snat` for non-admins (403). Show
  the box to everyone and let the error surface, or hide it for non-admins? The session does
  not keep the user's roles today, so hiding needs them read from the scoped token first. Ask
  before implementing.

## 31. Instance *Log* and *Console* tabs

> ✅ **Done** (Log, VNC/SPICE console). Decided with the user: sent only when
> `[console] enabled = true` (default off) **and** `[writes] mode = on`; dry-run shows the
> request instead, off rejects it. `server/console.rs` is the only home of these read-only
> POSTs and runs them through `Exec` (`call` is now `pub(super)`); AGENTS.md §1.3 says so.
> `api::run_instance_log(id, lines)` and `run_instance_console(id)` log user, project, client
> and mode like writes. Log: `os-getConsoleOutput` (`length` = `[console] log_length`, 35;
> none for *View Full Log*, shown in the same tab rather than a new one). Console:
> `remote-consoles` (`protocol`/`type` from `[console] type` = auto | vnc | spice; auto tries
> VNC, then SPICE when Nova refuses VNC), `os-getVNCConsole` below Nova 2.6
> (`needs::REMOTE_CONSOLE`); only for `ACTIVE` instances, in an iframe plus an *open alone*
> link; only http(s) URLs are accepted. Both are fetched with `LocalResource` when the tab
> opens (each console call makes a token). 5 tests in `console.rs` (exact bodies and paths,
> fallback, disabled, off, response parsing) plus settings tests; 213 tests pass, clippy clean
> on both targets. Not checked in the browser yet. Left: the serial console (WebSocket
> client), and confirming on the test cloud that the noVNC frame loads (the console proxy may
> refuse being framed by another origin).

**Goal.** The instance detail page has *Log* and *Console* tabs, but both only show
`K::ConsoleNotInPoc` (`pages/instance_detail.rs`, `Tab::Log | Tab::Console`). Horizon shows:

- *Log*: the last `INSTANCE_LOG_LENGTH` lines (35) of the serial console output, a *Log
  Length* box with *Go*, and *View Full Log* (the whole output as plain text in a new tab).
- *Console*: the noVNC (or SPICE / serial, per `CONSOLE_TYPE`) console in an iframe, with a
  link to open it alone ("Click here to show only console") and a hint that the keyboard needs
  a click inside first. Only for `ACTIVE` instances; others show a message.

**Implementation.**

- Both are POSTs to Nova `…/action` that read without changing the server, which AGENTS.md
  §1.1 and §1.3 forbid today. They need a narrow allow-list, decided with the user before
  coding: a read-only `server/console.rs` (not `fetch.rs`, not `OsAction`) with exactly these
  two calls, behind a `[console] enabled = true` switch in `moonlight.conf` (default off) and
  logged like writes. Update AGENTS.md §1 and `server/settings.rs` with it.
- Log: `server::os_get_console_output` (body `{"os-getConsoleOutput": {"length": N}}`;
  `length: None` for the full log). `#[server] get_instance_log(id, lines: Option<u32>)` in
  `api.rs`; the tab renders a `<pre>` with a length input (default 35, `[console]
  log_length`) and a *View Full Log* link to a plain-text route
  (`/project/instances/{id}/log`). Refresh on demand, not by polling.
- Console: `server::remote_console::create_26` (`POST /servers/{id}/remote-consoles`, Nova
  2.6+, protocol `vnc`/`spice`/`serial`, type `novnc`/`spice-html5`/`serial`) with
  `os_get_vncconsole_21` as the fallback below 2.6; gate with `needs::REMOTE_CONSOLE =
  ComputeMv(2, 6)` and the detected `compute_mv`. `[console] type = auto | vnc | spice |
  serial` mirrors `CONSOLE_TYPE`. The tab embeds the returned URL in an `<iframe>` (our CSP
  sets only `frame-ancestors`, so framing noVNC works) plus an *open alone* link. Fetch the URL
  only when the tab is opened: each call creates a console token on the cloud.
- Tests: request method, path and exact body for both calls (pure builders, no network),
  the microversion fallback, and the switch off returning `AppError::invalid`.
- Open questions: may these POSTs be sent while `[writes] mode = dry-run` (they don't change
  the server, but they do create console tokens), and should the switch default to off? The
  serial console needs a WebSocket client in the page: leave it for later unless asked.

## 32. Flavor popover: drop the *Ephemeral Disk* and *Swap* rows

> ✅ **Done.** The two `row(…)` lines are gone from `widgets::FlavorPopover`; it shows *ID*,
> *VCPUs*, *RAM* and *Root Disk* (checked with a real hover on the dev server). Fields,
> mapping, test and i18n keys stay for the instance *Specs* card, which still shows both rows:
> the open question below was not answered, so that card is unchanged. Clippy clean on both
> targets, 213 tests pass.

**Goal.** The flavor popover on the Instances list (item 9) shows *Ephemeral Disk* and *Swap*
rows, which are `-` or `0` on most flavors and only lengthen the card. Remove both rows from
the popover; vCPUs, RAM, root disk and the rest stay.

**Implementation.**

- `components/widgets.rs::FlavorPopover`: delete the `row(K::Ephemeral, …)` and
  `row(K::Swap, …)` lines.
- Keep `FlavorInfo.ephemeral_gb` / `swap_mb`, their mapping (`mapping::flavor_of`) and the test
  in `mapping.rs`: the instance detail *Specs* card (`pages/instance_detail.rs`) still uses
  them, and so do the `K::Ephemeral` / `K::Swap` i18n keys.
- Open question: should the *Specs* card on the instance detail page drop them too? If so,
  also remove the two fields, their mapping and test assertions, and the two i18n keys
  (`K::EphemeralDisk` stays: the flavor picker uses it).
- Verify in the browser: hover a flavor on the Instances list.

## 33. *Edit Image* with Horizon's fields

> ✅ **Done.** `ops::edit_image_dialog`: name, description, kernel and ramdisk IDs (only for
> `ami`/`aki`/`ari`), architecture, minimum disk and RAM, disk format (only while `queued`,
> from `[images] disk_formats`), visibility (`public` only with `needs::PUBLICIZE_IMAGE` =
> admin role, or when the image already is public) and protected. `Image` gained
> `min_disk_gb` / `min_ram_mb` (moved from `ImageDetail`) and `property()`.
> `OsAction::ImageUpdate { id, changes: ImageChanges }` carries only what changed; the pure
> `actions::image_patch` builds the JSON-Patch (`replace` for core fields, integers as
> integers, `add` / `remove` for the properties) and refuses an empty patch;
> `ImageSetProperties` (item 25) reuses it. No *Metadata* step: *Update Metadata* (item 25)
> covers it. Tests: `image_update_is_a_json_patch` (exact bodies), `edit_image_sends_only_the_changes`
> (fields per image type, `public` gating, diff). Not checked in the browser: neither *pokemon*
> nor *admin2* owns an image on the dev cloud. Left: `public` for custom roles (item 35).

**Goal.** *Edit Image* exists (row menu on Images and the image detail header, only for images
the project owns) but only edits *Name*, *Visibility* and *Protected*. Horizon's *Edit Image*
has two steps:

- *Image Detail*: *Image Name*, *Image Description*; *Image Requirements*: *Kernel ID* and
  *Ramdisk ID* (only for `aki`/`ari`/`ami` images), *Architecture*, *Minimum Disk (GB)*,
  *Minimum RAM (MB)*; *Image Sharing*: *Visibility*, *Protected*. *Format* is shown but
  only editable while the image is still `queued`.
- *Metadata*: the custom properties editor, which is item 25: link the two rather than build
  it twice.

**Implementation.**

- Data: the dialog is built from the list row (`model::Image`, `ops::image_items`), which lacks
  these fields. Add `description`, `architecture`, `kernel_id`, `ramdisk_id`, `min_disk_gb`,
  `min_ram_mb` to `Image` and fill them in `mapping::images` (`ImageDetail` already has
  `min_disk_gb` / `min_ram_mb`: move them into `Image` so both pages share them). Extend the
  mapping test with an image that lacks the optional properties.
- Write: replace the fixed patch in `server/actions.rs` (`ImageUpdate`, three `replace` ops) with
  one built from the changes only: `OsAction::ImageUpdate { id, changes: ImageChanges }` where
  every field is an `Option` (unchanged = `None`), and an empty text means "remove". Glance's
  JSON-Patch needs `add` for a property that may not exist (`add` replaces an existing one),
  `remove` to clear one (fails when it is absent, so only when the image had it), and
  `replace` for core fields (`name`, `visibility`, `protected`, `min_disk`, `min_ram`). Keep a
  pure `fn image_patch(old, changes) -> Vec<Value>` and test it: rename only (one op), clear
  the description (`remove`), set a new architecture (`add`), min disk to an integer (not a
  string), invalid visibility rejected, nothing changed (no request at all).
- UI: `Dialog::form` → a two-step dialog (`Step`, as *Create Network* does) or one form with
  section titles; kernel/ramdisk only when `disk_format` is `ami`/`aki`/`ari`; `Field::number`
  with `min 0` for the minimums; *Format* a select of `[images] disk_formats` only while the
  status is `queued`, else read-only text. New i18n keys in both languages (*Image
  Description*, *Architecture*, *Kernel ID*, *Ramdisk ID*, *Minimum Disk (GB)*, *Minimum RAM
  (MB)*, *Image Requirements*, *Image Sharing*).
- Visibility: only an admin may make an image `public` under Glance's default policy
  (`publicize_image`); offer `public` only with the admin role (`Requires::AnyRole`, item 30)
  and keep it when the image already is public.
- Open question: is the *Metadata* step needed in this item, or is item 25 enough later?

## 34. Hide actions on resources the project doesn't own

> ✅ **Done.** `NetworkRow.owned` (network `project_id` = the session's, from
> `mapping::networks(…, project_id)`); `ops::network_items(lang, &NetworkRow)` returns nothing
> for other projects' networks, in the list and the detail header, and the network detail
> hides *Create Subnet* and the subnet actions there (ports keep theirs: they may be the
> project's own ports on a shared network). `ops::security_group_items` gives `default` only
> *Manage Rules*. Tests: `networks_and_routers_resolve_names` (owned) and
> `foreign_networks_and_the_default_group_are_read_only`. Browser (dev cloud): no actions on
> the external and shared networks, *Manage Rules* only on `default`. Left: the subnet detail
> page of a foreign network still shows its menu (`SubnetRow` has no owner yet).

Found in the Horizon review of 2026-10-25 (dev cloud, project *pokemon*, user `admin2`).

**Goal.** Moonlight offers write actions that Horizon hides because the project can't perform
them:

- *Networks*: every row gets *Edit Network* (and its menu), including the external
  (`public-alh1`, `public-mad1`, `megatros-external1-alh1`, `public-dummy-alh1`) and shared
  (`t2c-cert-al-service-tenant`) networks of other projects. Horizon shows no actions on
  those rows, and *Edit Network*, *Create Subnet* and *Delete Network* only on the project's own
  (`route-1`, `route-2`).
- *Security Groups*: the `default` group gets *Edit Security Group* and *Delete Security
  Group*; Horizon only offers *Manage Rules* there (Neutron refuses to delete `default`, and
  renaming it is pointless).

**Implementation.** `ops::network_items(lang, id, name, admin_up)` has no owner: add the
network's `project_id` (or an `owned: bool` computed in `mapping::networks` from the session's
project, like `Image.owned_by_project`) to `NetworkRow` and return no items for foreign
networks; check the network detail header too, and that the subnet and port actions follow
the same rule. `ops::security_group_items`: no edit/delete when `name == "default"`. Tests
next to `allowed_actions_follow_horizon` for both. Then check the other panels for the same
pattern (subnets of shared networks, QoS policies already do it right: shared ones show no
actions).

## 35. Policy-aware actions: the cloud's custom roles

Found in the Horizon review of 2026-10-25.

**Goal.** On the dev cloud `admin2` has only the role `power_user` on *pokemon* (detected by
item 30's `Capabilities.roles`), not `admin`. Two consequences:

- Item 30's *Enable SNAT* never shows (`needs::SNAT` wants `admin`), although `ext-gw-mode`
  is there. Whether `power_user` may change `enable_snat` depends on the cloud's Neutron
  policy, which the API doesn't expose.
- Horizon offers *Edit Image* and *Delete Image* on public images owned by another project
  (Debian-13, RHEL-9, …; not on the protected `cirros-0.6.3`), so Horizon's policy files grant
  that to this role. Moonlight only offers them when `owned_by_project`.

Horizon decides with copies of the services' policy files (`POLICY_FILES`, `POLICY_DIRS`,
item 29); Moonlight mirrors the upstream defaults in `model::needs`.

**Implementation.**

- A `[policy]` section in `moonlight.conf` mapping the few rules Moonlight checks to roles,
  e.g. `snat = ["admin", "power_user"]`, `modify_public_image = ["admin"]`,
  `publicize_image = ["admin"]` (item 33), defaulting to the upstream rules. `needs` constants
  that depend on roles become functions of the configured lists (`Requires::AnyRole` takes a
  `&'static` slice today: keep the roles in `Capabilities` and check them against
  `prefs().policy` instead).
- Images: show *Edit Image* / *Delete Image* when owned, or when the role list allows it;
  `protected` images keep *Delete* hidden (Horizon does). *Update Metadata* (item 25,
  `ops::image_items`, today only when `owned_by_project`) follows the same rule as *Edit
  Image*; a Glance 403 already shows `MetadataForbidden`.
- The server still decides: a 403 surfaces as today.
- Open questions: which rules does this cloud grant `power_user` (ask the cloud operators, or
  read the policy files Horizon is deployed with)? Is reading oslo.policy YAML files worth it
  instead of a hand-written mapping?

**Settings that come with it** (moved from item 29): `POLICY_FILES` / `POLICY_DIRS`, if the
cloud's policies are read from files rather than detected.

## 36. Usage Summary lists deleted instances

> ✅ **Done.** `UsageSummary::listed()` keeps the servers whose state isn't `terminated`; the
> Overview table and the CSV rows use it, the period totals still count every server (as
> Horizon). Tested in `totals_count_only_active_servers_where_horizon_does`. Browser (dev cloud,
> *pokemon*): 5 rows, the same as Horizon, instead of 13.

Found in the Horizon review of 2026-10-25.

**Goal.** The Overview *Usage Summary* table shows 13 rows on *pokemon* (`dodrio-1..3`,
`dialga-1..2`, `test01`, `mewtwo` twice, …), Horizon 5: only the instances that still exist.
The extra rows are servers that ended during the period; `mewtwo` appears twice.

**Implementation.** `mapping::server_usages` (`server/mapping.rs`, fed by `fetch.rs` from
`os-simple-tenant-usage`) keeps every `server_usages` entry. Horizon lists only those with
`ended_at == null` in the table (the totals still count all of them). Filter in the mapper or
the page, keep the period totals unchanged, and extend
`server_usages_fall_back_to_the_id_and_tolerate_missing_fields` with an ended entry. The CSV
download should match Horizon too (it lists the same rows as the table).

## 37. Instance detail: rules per security group, *Image ID*

> ✅ **Done.** `fetch::instance` now also lists the project's security groups (8 calls in
> parallel, `soft`), and `mapping::instance_detail` fills
> `InstanceDetail.security_group_rules` (one entry per group name that matches exactly one
> listed group; remote groups by name through `describe_rule_with`). The *Security Groups*
> card lists each group with its rules. *Image ID* (copyable) comes from `boot_image_id`:
> Nova's `image.id`, else the boot volume's `volume_image_metadata.image_id` (`boot_volume`
> is now shared with `boot_image`). Tested in the instance detail mapping test. Browser:
> `test-win202-JL` shows the 4 rules of `default` and the image ID Horizon shows.

Found in the Horizon review of 2026-10-25.

**Goal.** On the instance detail *Overview*, Horizon lists the rules under each security group
(`default`: "ALLOW IPv4 from default", "ALLOW IPv6 to ::/0", …); Moonlight shows only the
group name. Horizon also shows *Image ID* next to *Image Name* (also for volume-booted
instances, from the boot volume's image metadata); Moonlight has no *Image ID*.

**Implementation.** `pages/instance_detail.rs::overview`; the rules come from the security
groups the fetcher may already load (`fetch::instance`), else one `security_groups` GET
filtered by name for the project, summarised with `mapping::describe_rule` (already used by
the Security Groups detail). The image ID is in `Instance.image_source` / the volume's
`volume_image_metadata.image_id` (item 1).

## 38. Small gaps from the Horizon review (October 2026)

> ✅ **Done**, all but the *Networks* point, which stays as it is by choice. *Server Groups*:
> *ID* column and humanised policies (`i18n::server_group_policy`). *Security Groups*:
> *Shared* column (`SecurityGroupRow.shared`). *Images*: visibility capitalised
> (`i18n::image_visibility`, list and detail); the detail shows *Description* (out of the
> custom properties), *Virtual Size* and *Tags*. *Instances*: `allowed` puts *Start Instance*
> first when it is offered (shut-off instances). *Router detail*: each external fixed IP with
> its subnet (`RouterDetail.gateway_ips` is `(ip, subnet_id)`). *API Access*: services without
> an endpoint in the region are listed with `-` (`os::catalog_listing`; detection keeps using
> `os::catalog`), so *Ceilometer* shows as in Horizon (12 rows). Tests for each mapper/helper
> (`visibility_and_policies_read_like_horizon`, `allowed_actions_follow_horizon`,
> `api_access_also_lists_services_without_an_endpoint_here`). Browser (dev cloud, project
> *admin2*): API Access 12 rows, image detail and list, security groups *Shared*; server
> groups and routers had no rows in that project.

Found in the Horizon review of 2026-10-25 (dev cloud, project *pokemon*). Each is small; take
them in any order, or fold the ones you like into item 27.

- *Server Groups*: Horizon has an *ID* column and shows the policy humanised (*Soft Anti
  Affinity*); Moonlight shows `soft-anti-affinity` (and a *Members* count Horizon lacks:
  keep it).
- *Security Groups*: Horizon has a *Shared* column (RBAC-shared groups); Moonlight has
  *Rules* instead. Add *Shared*.
- *Images*: *Visibility* is lowercase (`public`) where Horizon capitalises it (*Public*), in
  the list and the detail. The detail lacks *Virtual Size*, *Tags* and a proper *Description*
  row (it shows under *Custom Properties* as `description`).
- *Instances*: the split button's first action for a `SHUTOFF` instance is *Create Snapshot*;
  Horizon puts *Start Instance* first (the action most likely wanted). Order the menu by
  state like Horizon in `ops::allowed`.
- *Router detail*: Horizon shows the subnet of each external fixed IP; Moonlight only the IP.
- *API Access*: Horizon lists 12 services, Moonlight 11: *Ceilometer* is missing. Find out
  why (no endpoint in `es-central-1`, or a service type the catalog filter drops) and list it
  like Horizon.
- *Networks*: for external networks whose subnets the project can't see, Moonlight shows the
  subnet IDs, Horizon an empty cell. Keep the IDs (Moonlight's convention), unless they turn
  out to confuse users.
- Not gaps (checked): Key Pairs, Floating IPs, Trunks, Load Balancers and Routers lists match;
  Volumes and Snapshots lack Horizon's *Group* / *Group Snapshot* columns, which come with the
  Cinder Groups panels (item 5); Network QoS also lists other projects' shared policies
  (without actions), which Horizon doesn't: fine.

## 39. Language and Theme inside the user menu

> ✅ **Done.** The header keeps region, project and user. `layout::UserMenu` has a *Theme*
> segmented control (`ThemeSegments`: three joined icon buttons, half circle · sun · moon for
> Auto · Light · Dark, named by `aria-label` and `title`; `role="radiogroup"`, `.segmented`)
> and a *Language* dropdown nested in it (`<details class="submenu">`, current language on the
> right, closes after a pick); picks apply at once
> and leave the user menu open. *System* is now labelled *Auto* / *Automático* everywhere and
> `Theme::ALL` is ordered Auto, Light, Dark. The login page keeps `ThemeMenu` /
> `LanguageMenu`, now built on the shared `ThemeChoices` / `LanguageChoices`. Clippy clean on
> both targets, 213 tests pass. Browser (dev server): Dark and Español apply without reload,
> `ml_theme` / `ml_lang` cookies set, after reload SSR renders `data-theme="dark"` and
> `lang="es-ES"` with no console warnings. Not checked: the login page (would need signing
> out) and keyboard navigation inside the submenu.

**Goal.** The header has three menus side by side: Theme (icon only), Language (globe + `EN`)
and the user (`admin2`). Move Language and Theme into the user dropdown so the header only
keeps region, project and user. Horizon does the same: its user menu holds *Settings* (where
the language is chosen), *Help*, the theme picker and *Sign Out*. The choice must stay
one click away and be applied instantly, as today.

**Implementation.**

- `components/layout.rs`: `Layout` renders `<ThemeMenu/>` and `<LanguageMenu/>` before
  `UserMenu`; drop them there and add two radio groups to `UserMenu`'s `menu-list`, after the
  domain line and before the links: a *Theme* group (`Theme::ALL`, `role="menuitemradio"`,
  `aria-checked`, `theme.set(t)`, as `ThemeMenu` does) and a *Language* group (`Lang::ALL`,
  `native_name()`, `lang=` attribute, `i18n.set(l)`). Use `role="group"` with
  `aria-labelledby` on a small heading (`K::Theme`, `K::Language`, both exist) and separators
  (`menu-sep`) between groups and before *Sign Out*. Close the menu after a pick (a
  `NodeRef<Details>` for `UserMenu`, like the other menus' `close(details)`), or keep it open
  so both can be changed at once: decide while doing it.
- Keep `ThemeMenu` / `LanguageMenu` as they are for the **login page** (`pages/login.rs`), which
  has no user menu. Extract the two lists into small shared components (`ThemeChoices`,
  `LanguageChoices`) used by both, so the markup and behaviour stay in one place.
- CSS (`style/main.css`): group headings and the selected mark inside `.menu-list`; tokens
  only, no hex.
- Show the current values in the user menu summary? Probably not: the summary stays
  `admin2 ▾`. The header gets narrower, which helps phone widths.
- Verify in the browser: both choices apply without reload, the `ml_lang` / `ml_theme` cookies
  are set, hydration still matches after reload (SSR renders the same menu), keyboard
  navigation reaches the radios, and the login page is unchanged.

## 40. *Any Availability Zone* instead of *— None —* in zone selectors

> ✅ **Done.** `Field::empty_label` → `Combo`'s `empty_label` prop replaces *— None —*; set
> to `K::AnyAvailabilityZone` on the zone fields of *Launch Instance*, *Unshelve Instance* and
> *Create Volume*. Requests are unchanged. Tested in `zone_selectors_offer_any_zone`; browser:
> the launch wizard shows *Any Availability Zone*, `alh1`, `mad1`.

**Goal.** In *Launch Instance* (step *Details*), the *Availability Zone* dropdown starts with
*— None —* (`K::NoneOption`, the generic empty choice of every optional select). For a zone,
an empty value means "let the scheduler pick", so the label should say so: *Any Availability
Zone* / *Cualquier zona de disponibilidad*, as Horizon's launch wizard does. The same applies
to the other zone selectors: *Unshelve Instance* (keeps the instance's zone when empty: there
*Any* is also right, and its help `K::AnyZone` explains it) and *Create Volume*.

**Implementation.**

- `components/select.rs::Combo` inserts `Choice::new("", i18n.t(K::NoneOption))` for
  non-required fields; give it an optional `empty_label: Option<K>` prop that replaces
  `K::NoneOption`.
- `components/dialog.rs`: a `Field::empty_label(K)` builder storing it on `Field` (next to
  `help`), passed to `<Combo>` in `FieldView`'s `Kind::Select` arm.
- `components/ops.rs`: `.empty_label(K::AnyZone…)` on the three `"az"` fields (launch, unshelve,
  create volume). New i18n key `AnyAvailabilityZone` in both languages (`AnyZone` is the
  unshelve help text, keep it).
- Nothing changes in the request: an empty value still omits `availability_zone`.
- Test: the launch dialog's `az` field carries the label (`ops` tests), and the select shows it
  in the browser.

## 41. Launch: load the customization script from a file

> ✅ **Done.** `Field::from_file(limit)` adds `dialog::FileLoad` (*Load from a file*, a hidden
> `<input type="file">`) above the text area and `Script size: N bytes of 16.00 KB` under it
> (red past the limit). The file is read in the browser (`File::text()` through
> `wasm-bindgen-futures`, new optional dependency of `hydrate`; `web-sys` gained
> `HtmlInputElement`, `FileList`, `File`, `Blob`); too large files are refused before reading
> and non-text files after (`dialog::file_problem`). Used on the launch dialog's `user_data`.
> Tests: `script_files_are_checked_before_filling_the_field`. Browser: a 33-byte cloud-init
> file filled the text area and the counter; the dialog was cancelled.

**Goal.** *Launch Instance* → *Configuration* has a *Customization Script* text area
(`user_data`, 16 KB limit `MAX_USER_DATA_BYTES`, checked in the dialog and on the server), but
the script can only be typed or pasted. Horizon also offers *Load Customization Script from a
file*: a file picker whose contents fill the text area (still editable, and *Script size: N
bytes of 16.00 KB* under it). Add the same; the file never leaves the browser except as the
`user_data` the launch already sends.

**Implementation.**

- Dialog engine (`components/dialog.rs`): an option on `Field::area`, e.g.
  `.load_from_file(accept)`, rendering an `<input type="file">` (`accept=".sh,.yaml,.yml,
  .txt,.cfg,text/*"` or none, as Horizon) next to the label. On `change`, read the first file
  with `File::text()` (a `Promise`, awaited with `wasm_bindgen_futures::spawn_local` +
  `JsFuture`), and `put()` its text into the field, as typing would. Reject before reading
  when `file.size() > MAX_USER_DATA_BYTES` (`K::UserDataTooBig`, already translated), and
  show non-UTF-8 files as an error instead of mangled text.
- `Cargo.toml`: `web-sys` features `HtmlInputElement`, `FileList`, `File`, `Blob`; add
  `wasm-bindgen-futures` (and `js-sys` if needed) as regular dependencies, like `web-sys`
  (AGENTS.md: code compiled for both targets). The reading code is `#[cfg(feature =
  "hydrate")]`; SSR renders only the input.
- A live byte counter under the text area (`N / 16 KB`), shared with paste/typing, so the
  limit is visible before submitting.
- `components/ops.rs`: `.load_from_file(…)` on the `user_data` field of the launch dialog
  (line ~112). i18n keys: *Load from a file* / *Cargar desde un archivo*, *Script size* /
  *Tamaño del script*.
- Tests: the byte counting and size check as a pure function (`ops` tests); the file reading
  itself in the browser only (dry-run: pick a file, see the text area filled and the preview
  body carrying the base64 `user_data`).

## 42. Instance menu: *Edit Security Groups* (all the instance's ports)

> ✅ **Done.** `Instance.security_groups` (names, deduplicated: Nova repeats a group per port;
> `mapping::server_security_groups`, shared with the detail mapper). `Op::EditSecurityGroups`
> after *Edit Instance*, not for shelved instances (`ops::allowed`) and hidden when the
> instance has no addresses: Nova would answer 400 (the open question, settled that way).
> `ops::security_groups_dialog`: checkbox list of `ChoiceSet::SecurityGroups` (names) preset
> with the current ones; the action is the difference (`list_diff`), *Nothing changed*
> refused. `OsAction::ServerSetSecurityGroups { id, add, remove }` sends one
> `addSecurityGroup` / `removeSecurityGroup` per group and records each like a batch item
> (`+ web`, `- default`), so a failure names its group. Tests: the dialog's diff and its
> visibility, and the exact Nova bodies in dry-run. The filtered picker is item 43.
> Browser (ttcp-dev, 2026-10-26): the item follows *Edit Instance*, is hidden on an instance
> without addresses, presets `default`, and *Save* unchanged says *Nothing changed.* Not
> submitted.

**Goal.** The instance row menu and detail header have *Edit Port Security Groups* (one port at
a time) but no *Edit Security Groups* for the instance as a whole. Horizon puts that in *Edit
Instance* → *Security Groups* tab: the groups of the server, added or removed on every port at
once through Nova. Offer it as its own *Edit Security Groups* item next to *Edit Instance*
(Horizon's order: *Edit Instance*, *Update Metadata*, *Edit Port Security Groups*).

**Implementation.**

- Data: `Instance` has no security groups; add `security_groups: Vec<String>` (names, from
  the server's `security_groups`, deduplicated, as `InstanceDetail.security_groups` does in
  `mapping::instance_detail`) to the list row.
- Write: `OsAction::ServerSetSecurityGroups { id, add: Vec<String>, remove: Vec<String> }` →
  one Nova action per group, `POST /servers/{id}/action` with `{"addSecurityGroup": {"name":
  …}}` / `{"removeSecurityGroup": {"name": …}}` (SDK `compute::v2::server::add_security_group`
  / `remove_security_group`, both present in 0.22.5), run like a batch so a
  failure names the group. Nova takes groups **by name** (`ChoiceSet::SecurityGroups`, not
  `SecurityGroupIds`). Dry-run test with the exact bodies; refuse an empty change.
- UI: `Op::EditSecurityGroups` in `ops::allowed` (not while a task runs; Horizon also hides it
  for shelved instances, whose ports are unbound) and its dialog: `Field::pick_many`
  (`Source::Set(ChoiceSet::SecurityGroups)`) preset with the current names; the change is the
  diff. New i18n key *Edit Security Groups* / *Editar grupos de seguridad*.
- Open question: an instance without ports (or with port security off) can't take groups;
  Nova answers 400. Show the error, or hide the item when the instance has no addresses?

## 43. Security group pickers with a filter (*Allocated / Available*) when editing

> ✅ **Done** (asked for during item 42). *Edit Security Groups* and *Edit Port Security
> Groups* use `Field::pick_many` (the launch wizard's *Allocated / Available* tables): the
> filter matches name and description (the choices already carried the description cell),
> and the dialogs size themselves as medium. The port dialog's `on_change` preset works
> unchanged (same comma list). Also asked: the two menu items now sit together, *Edit Port
> Security Groups* right after *Edit Security Groups* (`ops::allowed`; still offered on
> shelved instances, unlike the instance-wide one). Test:
> `security_group_editors_are_filtered_tables_next_to_each_other`. Browser (ttcp-dev): the
> port's group preset under *Allocated*, filtering `ssh` leaves *Allow-SSH*; not submitted.

**Goal.** *Edit Port Security Groups* uses a checkbox list (`Field::multi`) of every security
group: long and unfiltered on projects with many groups. The launch wizard already has
Horizon's *Allocated / Available* tables with a search box (`Field::pick_many`, `PickTable`
in `components/pick.rs`). Use the same picker in *Edit Port Security Groups* and in item 42's
*Edit Security Groups*, so both dialogs look and filter alike: allocated groups on top (in
order), available ones below with a filter, a count, and the group descriptions as a second
cell.

**Implementation.**

- `ops::port_security_groups_dialog`: replace `Field::multi("groups", …)` with
  `Field::pick_many("groups", …, Source::Set(ChoiceSet::SecurityGroupIds))`; the `on_change`
  that presets the port's groups keeps working (the value is the same comma list).
- `fetch::choices` for `SecurityGroups` / `SecurityGroupIds`: make sure each `Choice` has the
  description as a cell, so the tables show it and the filter matches it (`pick::matches`).
- The dialog gets taller: check its size class (item 28) and that the picker scrolls inside it.
- Tests: the dialog's field kind and that a preset port fills *Allocated* (ops tests);
  browser check with a project that has several groups.

## 44. ✅ Instance *Interfaces* tab: *Edit Security Groups* and *Edit Port*, as Horizon

> ✅ **Done (2026-10-26).** `fetch::instance` adds `ports?device_id=` (9 parallel GETs, `soft`)
> and `mapping::port_settings` fills `Interface::port: Option<PortSettings>` (name, admin
> state, VNIC type, port security defaulting to `true`, group IDs); `PortRow` gained
> `port_security` and `security_group_ids` (`PortRow::settings`). `OsAction::PortUpdate` has
> only `Option` fields; `PortSettings::changes` builds it with what changed (groups compared
> as a set) and clears the groups when port security goes off, in the same PUT. One
> `ops::edit_port_dialog` (wizard, *Info* and *Security Groups*, medium size) serves the port
> page, the ports tables and `ops::instance_interface_items` (*Edit Security Groups* opens on
> the second tab through the new `Dialog::starting_at`; then *Edit Port*, *Detach Interface*
> last). The groups step is `enabled_if` port security is on. VNIC type needs
> `needs::PORT_BINDING` (`binding`), port security `needs::PORT_SECURITY` (`port-security`);
> an unlisted current type stays selectable. The tab now shows *Name* (else the start of the
> ID, linked) and *Admin State*. Tests: `port_changes_send_only_what_changed`,
> `port_security_off_clears_the_groups_in_the_same_request`,
> `port_update_sends_only_the_changed_fields` (rename only, port security off, groups only,
> VNIC type, unknown type refused) and the merged port in
> `detail_joins_volumes_interfaces_actions_and_fault`. Browser (ttcp-dev, dialogs opened, never
> submitted): *test-l4-24c* loads in 9 API · 0.60 s, *Edit Security Groups* opens on its tab
> with `default` allocated, unticking *Port Security* disables that tab, the port page opens on
> *Info*. The open question is settled: the instance menu keeps *Edit Port Security Groups*
> too. Also fixed: hovering the current wizard step made its label unreadable (all wizards).

**Goal.** The instance detail *Interfaces* tab only has *Detach Interface* per row. Horizon
has, per port, *Edit Security Groups* (the split button) and *Edit Port* (in the menu), both
opening one *Edit Port* dialog with two tabs:

- *Info*: *Name*, *Enable Admin State*, *Binding: VNIC Type* (*Normal*, *Direct*, *MacVTap*,
  …), *Port Security* (turning it off clears the port's groups; Horizon explains that in the
  side help);
- *Security Groups*: the port's groups in an *Allocated / Available* picker (item 43), shown only
  while *Port Security* is on.

*Edit Security Groups* opens it on the second tab. Keep *Detach Interface* last and red. The
tab also shows *Name* and *Admin State* columns in Horizon (Moonlight shows *Port ID*).

**Implementation.**

- Data: `Interface` (from `os-interface`) has no port name, admin state, VNIC type, port
  security or groups. Fetch the server's ports in `fetch::instance` (`ports?device_id={id}`,
  one more parallel GET, `soft`) and merge them in `mapping::instance_detail`: add `name`,
  `admin_up`, `vnic_type`, `port_security`, `security_group_ids` to `Interface`. Test with
  API-shaped JSON (port security missing → `true`).
- Write: extend `OsAction::PortUpdate` with `vnic_type: Option<String>`,
  `port_security: Option<bool>`, `security_group_ids: Option<Vec<String>>` (only changes are
  sent; port security off sends `security_groups: []` in the same PUT, as Neutron requires).
  Dry-run tests for: rename only, port security off, groups only.
- UI: `Dialog` steps as tabs (as *Launch Instance*), `initial_step` for *Edit Security
  Groups*; `Field::when("port_security", "true")` on the picker. Reuse the dialog from the
  port detail page (`ops::port_items`, which today only edits name and admin state).
- Gating: `binding:vnic_type` needs the `binding` extension; *Port Security* needs
  `port-security` (`model::needs`).
- Open question: Horizon lists *Edit Port Security Groups* in the instance menu too; keep both
  entry points?

## 45. *Create Image* (from a file or a URL)

> 🔗 **Issue:** [#2]
>
> 🚧 **In progress.** All four slices are built, and real file uploads work against the test
> cloud in both modes: `proxy` (2026-11-05) and `direct` (2026-11-15, by the user once the test
> cloud's Glance allowed CORS). Left: a real *URL* import (`web-download`), so far covered only by
> the dry-run test; then close #2.
>
> `OsAction::ImageCreate(ImageSpec)` (`model.rs`) creates the record (`POST /v2/images`, typed
> SDK request) and, when the spec has a URL, the `web-download` import (`actions.rs`; formats,
> visibility and URL checked before sending; custom properties may not be Glance core keys).
> Dry-run test `image_create_records_then_imports_the_url` asserts both requests, and that
> without a URL only the record is sent. Dialog: `ops::create_image_dialog` (name,
> description, *Image Source*, URL, format, kernel/ramdisk for AMI, architecture, minimum disk
> and RAM, visibility, protected, metadata). The Images list polls `queued` / `saving` /
> `importing` rows (`widgets::image_busy`, tested) and shows the busy bar.
>
> **Settings gate the source, not the button.** *Create Image* is always on the Images list,
> as in Horizon. `[images] allow_location` (`IMAGES_ALLOW_LOCATION`, default `false`) only
> decides whether *URL* is offered in the dialog's *Image Source*; the other choice, *None*,
> creates the record alone (a `queued` image to fill by other means). Slice 3 adds *File* the
> same way, gated by `[images] upload`. A first version hid the whole button behind
> `allow_location`; that was wrong. Documented in `CONFIGURATION.md` and
> `moonlight.conf.example`.
>
> **Gaps closed.** `os::capabilities` reads `GET /v2/info/import` into
> `Capabilities::image_import` (fails open when unreadable); `needs::IMAGE_URL_IMPORT`
> (`Requires::ImageImport("web-download")`) hides *URL* in the dialog when Glance has the method
> off. `Image::import_failed` (from `os_glance_failed_import`) shows an *Import failed* pill,
> with Glance's reason as its tooltip, in the Images list's status column. Tests:
> `url_import_needs_glance_web_download`, `failed_import_reason_comes_from_os_glance_failed_import`,
> `import_methods_read_glances_wrapped_list`.
>
> **Slice 3 built (File upload).**
> `[images] upload = off | proxy | direct` (default `off`) and `max_upload_gb` (default 20;
> `prefs::ImagePrefs`, validated in `settings.rs`, documented in `CONFIGURATION.md` and
> `moonlight.conf.example`). The dialog (`ops::create_image_form`) offers *File* under *Image
> Source* when the mode isn't `off`, with a file field (`Kind::File`, `components/upload.rs`):
> picking a file preselects its disk format and a file over the limit is refused on the field
> and again in `build`. `OsAction::ImageCreate` carries `ImageSpec::upload_bytes`; `apply` creates
> the record and `Exec::note_upload` previews the streamed `PUT` (dry-run test
> `image_create_records_then_imports_the_url`). `ActionOutcome::created` returns the new ID, and
> the dialog then uploads with an `XMLHttpRequest` (progress bar, *Cancel upload*); a failed or
> cancelled upload shows *The upload did not finish* with *Delete Image* for the `queued` record.
>
> - `proxy`: `PUT /upload/image/{id}` (`server/upload.rs::proxy`, registered in `main.rs`) checks the
>   session, mode, `[writes] mode = on`, `Content-Length` and the limit, and streams the body to
>   `PUT /v2/images/{id}/file` with a `reqwest` client that honours `[tls]`. Nothing is buffered.
> - `direct`: server fn `get_image_upload_ticket` makes the same checks and returns Glance's URL
>   plus the scoped token (`UploadTicket`, its `Debug` hides the token); the browser `PUT`s to
>   Glance, which needs CORS (`[cors] allowed_origin`, `PUT`, `X-Auth-Token`, `Content-Type`).
> - AGENTS.md §1.2/§1.3 now name this write outside `Exec` and the token handed to the page.
>
> **Dialog layout.** *Create Image* is a wizard like Horizon's: *Image Details* and a
> *Metadata* step (the plain key/value editor; the catalog picker belongs to item 25).
> `Field::half` (`.wizard-pane > .field.half`) pairs *Image Source* with its *URL* / *File*,
> *Disk Format* with *Architecture* (its hint is a tooltip), *Minimum Disk* with *Minimum RAM*,
> and *Visibility* with *Protected*; *Description* has two rows (`Field::rows`). The first step
> is 648 px tall, so it fits a 729 px window without scrolling (an AMI image adds its kernel and
> ramdisk rows). The file field is an in-page *Choose a file…* button (`.file-load`), not the
> browser's native control. Seen in the browser in dry-run, not submitted.
>
> **Dialog capped to the window** (2026-11-05). Every `.modal` is a flex column with
> `max-height: calc(94dvh - 16px)` (the backdrop's padding); in a form only `.wizard-pane`
> scrolls, so the title and Cancel / Next / submit stay in view. The wizard's steady
> `min-height` becomes `min(380px, 100dvh - 240px)`. Seen in the browser at 1280×600 (pane
> 414 px with 520 px of content, footer at 562 of 598 px, page not scrolling) and 400×640.
> Popups in dialogs (combos, tooltips) are `position: fixed`, so the scroll box doesn't clip
> them.
>
> **Real upload, `proxy`** (2026-11-05, test cloud, `[writes] mode = on`, user approved): a
> 1 MiB raw file built in the page, *File* source. `POST /v2/images`, then
> `PUT /upload/image/{id}` → 204; the row reached *Active* (RAW, 1 MB) and was then deleted with
> *Delete Image*. `moonlight.conf` went back to `upload = "direct"`.
>
> **`direct` needs CORS the test cloud doesn't have.** A preflight
> (`OPTIONS …/v2/images/{id}/file`, `Origin` Moonlight's, asking for `PUT` with `x-auth-token`
> and `content-type`) answers 200 with no `Access-Control-Allow-*` header, for both the Tailscale
> and the `localhost` origin, so a browser refuses the `PUT`. Operators of such a cloud should use
> `proxy`.
>
> **`max_upload_gb` default: 20 GiB** (user's choice, "for now"; `prefs.rs`, `CONFIGURATION.md`,
> `moonlight.conf.example`).
>
> **Real upload, `direct`** (2026-11-15): after the test cloud's Glance was given CORS for
> Moonlight's origin (`[cors] allowed_origin`, with `PUT`, `X-Auth-Token` and `Content-Type`), the
> user uploaded an image straight from the browser to Glance successfully.
>
> **Uploads run in the background** (2026-11-14, user's choice over a minimisable dialog or a
> second "pick the file" dialog: a big file must not hold the dialog open). On *Create Image*
> with *File* the dialog closes as soon as the record exists and hands the file to the jobs tray:
> `Jobs::upload` (`components/jobs.rs`) and a `Transfer` card with the image name, a progress
> bar, `58% · 1.2 GB / 2.1 GB`, speed and time left (`Transfer::rate`, `i18n::upload_rate`) and
> *Cancel upload*. A clean upload bumps the data version and fades; a failed or cancelled one
> keeps its reason and offers *Delete Image* for the `queued` record. While one sends, a
> `beforeunload` listener in `JobsTray` makes the browser ask before closing or reloading the
> tab; moving between pages doesn't stop it. The Images list shows an *Uploading 58%* pill on
> the row (`pages/lists.rs::image_status`, `Jobs::upload_percent`). `upload::take()` takes the
> picked file at submit, so a dialog opened meanwhile can pick another. The dialog's
> `Phase::Uploading` / `UploadFailed` are gone; dry-run still shows the preview. Tests:
> `a_transfer_counts_bytes_speed_and_time_left`, `a_cancelled_upload_keeps_its_reason`,
> `an_upload_rate_rounds_the_time_left_up`.
>
> Narrowing the token `direct` hands the page (an application credential with one access rule)
> moved to item 95 ([#17]).

**Goal.** The Images panel has no *Create Image* button; Horizon's is a dialog with:

- *Image Details*: *Image Name*, *Image Description*;
- *Image Source*: *File* (browse) or, when `IMAGES_ALLOW_LOCATION` is on, *URL*; *Format*
  (`disk_formats`, preselected from the file extension);
- *Image Requirements*: *Kernel* / *Ramdisk* (AMI-style formats), *Architecture*, *Minimum Disk
  (GB)*, *Minimum RAM (MB)*;
- *Image Sharing*: *Visibility* (`public` for admins), *Protected*;
- *Metadata* (custom properties).

After *Create Image* the row appears as `queued` / `saving` with a progress indication, then
`active`. Uploads of several GB must work without the server holding the file in memory.

**Implementation.** Split in slices; the fields reuse item 33 (`edit_image_dialog`'s fields
and `ImageChanges` rules) and item 41 (file input), the settings come from item 29.

1. *Record only*: `OsAction::ImageCreate(ImageSpec)` → `image::v2::image::create` (`POST
   /v2/images` with name, disk/container format, visibility, protected, min_disk, min_ram and
   custom properties). Dry-run test with the exact body. On its own it leaves a `queued`
   image, so it ships together with slice 2 or 3.
2. *From a URL*: Glance image import `web-download` (`image::v2::image::import::create`, `POST
   /v2/images/{id}/import` with `{"method": {"name": "web-download", "uri": …}}`), offered only
   when `GET /v2/info/import` lists the method (detected like the other capabilities, item 19)
   and `[images] allow_location` is on. Validate the URL (http/https only). Dry-run test with
   both requests (create, then import with the placeholder ID).
3. *From a file*, with the upload method set by the operator in `moonlight.conf`:
   `[images] upload = off | proxy | direct` (Horizon's `HORIZON_IMAGES_UPLOAD_MODE`: `off`,
   `legacy`, `direct`). `proxy` sends the file through Moonlight; `direct` has the browser
   send it straight to the image service's (Glance) endpoint. Default `off`, so nothing
   changes until an operator enables it. *File* is offered under *Image Source* (next to
   *URL* and *None*) only when the mode isn't `off`; `[images] max_upload_gb` limits both
   modes, checked in the dialog before the upload starts. The image record (slice 1) is
   always created by the server.
   - `proxy` (Horizon's `legacy`, through Moonlight): a dedicated axum route (not a server
     function: server functions buffer the body) receives the browser's file as a stream and
     forwards it to `PUT /v2/images/{id}/file` (`application/octet-stream`) with the
     session's scoped token, chunk by chunk. The SDK's endpoints take the whole body as
     `Vec<u8>`, so this is a raw streamed HTTP request to the catalog's image endpoint: a write
     outside `OsAction` / `Exec` that needs an explicit, narrow exception in AGENTS.md §1.2,
     like the console calls (§1.3), gated by `[writes] mode = on` (dry-run shows the create
     request and "would upload N bytes"). The route checks the session like the rest. Costs
     bandwidth and no disk (nothing is written locally).
   - `direct` (straight from the browser to the image service, as Horizon's `direct`): the
     server creates the record and returns the upload URL (catalog image endpoint +
     `/v2/images/{id}/file`) plus a token for that single request; the browser `PUT`s the file
     there itself. Needs the image service to allow CORS from Moonlight's origin
     (`allowed_origin` in Glance's `[cors]`), and it hands a scoped Keystone token to the
     page, which Moonlight otherwise never does (AGENTS.md §1.5–6: tokens stay in the
     encrypted cookie). So: document the trade-off in CONFIGURATION.md, send the token only
     in the response of that call (never stored, never logged), and prefer a token restricted
     to the image service if the cloud offers application credentials with access rules (item 95).
     `[writes] mode` still applies: in dry-run the server returns the preview and no token.
   - Progress in both modes from the browser's upload events (`XMLHttpRequest.upload`), with
     a cancel button; a cancelled or failed upload leaves a `queued` image that the dialog
     offers to delete.
4. Polling: the Images list polls `queued` / `saving` / `importing` rows like busy instances
   (`poll_while_busy`), and shows `os_glance_failed_import` when an import fails.

Decided: both upload modes, selected in `moonlight.conf` (`[images] upload`), default `off`.
Settled on 2026-11-05: `max_upload_gb` defaults to 20, and the dev cloud's Glance has no CORS,
so `direct` doesn't work there. "Straight into Cinder" was read as straight into the image
service (Glance): an upload into a Cinder volume would be a different feature (*Upload to
Image* goes the other way).

**Settings that come with it** (moved from item 29): `[images] upload` = off | proxy | direct
(`HORIZON_IMAGES_UPLOAD_MODE`), `max_upload_gb`, and `allow_location` (`IMAGES_ALLOW_LOCATION`, the
*From a URL* source). Document them in `CONFIGURATION.md` and `moonlight.conf.example`.

## 46. Refresh volumes and snapshots while they change state

> ✅ **Done.** `widgets::volume_busy` / `snapshot_busy` (the states listed below; tested,
> including the `error_*` states that must not poll). `list_page!` takes an optional
> `busy = fn(&T) -> bool`: it runs `poll_while_busy` and shows *Updating…* in the header
> (every list goes through it; lists without `busy` never poll). Volumes and Snapshots use it,
> and their *Status* cell is `lists::moving_status` (pill + busy bar). The volume and
> snapshot detail pages poll the same way and show the bar and *Updating…* next to the
> status; a volume deleted while its page is open ends in the friendly not-found page
> (`render` → `ErrorPage`), which also stops the polling. Browser: with every volume settled
> there is no polling and no chip; a running transition wasn't seen (it needs a write).

**Goal.** After *Create Volume*, *Delete Volume*, *Extend*, *Attach*, *Upload to Image*… the
Volumes list shows the state at the moment of the action (`creating`, `deleting`,
`extending`) and stays there until the user presses refresh. Instances already refresh
themselves while busy (item 11, `widgets::poll_while_busy`). Do the same for volumes and
volume snapshots: while any row (or the open detail page) is in a transitional state, refetch
every `[ui] poll_interval_ms` (5 s) for at most `POLL_FOR_MS` (10 min), show the
indeterminate bar in its *Status* cell, and stop as soon as nothing is moving. A deleted
volume disappears from the list on the first refresh after Cinder removes it (Horizon does the
same with its row-level AJAX updates).

**Implementation.**

- Transitional states, a pure `fn volume_busy(status) -> bool` in `widgets.rs` next to
  `is_busy` (tested): volumes `creating`, `deleting`, `extending`, `attaching`, `detaching`,
  `downloading`, `uploading`, `retyping`, `backing-up`, `restoring-backup`, `reserved`,
  `awaiting-transfer`, `maintenance`; snapshots `creating`, `deleting`, `updating`,
  `restoring`, `backing-up`, `unmanaging`.
- `pages/lists.rs`: the `list_page!` macro has no polling; add an optional `busy: fn(&T) ->
  bool` argument (or a second macro arm) that wraps `poll_while_busy(data, move || data rows
  any busy)`, and use it for `VolumesPage` and `SnapshotsPage`; show `<Busy/>` in the status
  column for busy rows (as `instances.rs` does) and the *Updating…* chip in the header.
- `pages/details.rs`: `VolumeDetailPage` / `SnapshotDetailPage` poll the same way; a volume
  that was deleted while its page is open turns the next fetch into a 404: show the friendly
  not-found page (item 14) instead of an error loop, and stop polling.
- Polling is GET only (check with `read_network_requests`, AGENTS.md); the rounds counter
  resets after every user action (`data_version` bump), so a new action starts a new window.
- Later, the same helper serves images (`queued` / `saving` / `importing`, item 45), floating
  IPs and load balancers (`PENDING_*`).

## 47. 🐞 FIX: long row menus (instances) run off the screen

> ✅ **Done.** `dialog::menu_box` (pure, tested in `long_menus_stay_reachable`) places the fixed row
> menu: below when its natural height (`scroll_height`; `offset_height` was already capped by the
> CSS 70vh) fits, above when only that fits, else on the side with more room with `max-height` set
> to that room so the list scrolls inside; `left` clamped to both viewport edges. `place_menu`
> applies it as `left/top/max-height`. Verified in a 729 px window on ttcp-dev: first instance row's
> menu (16 items, 593 px) opens below and ends at 721 px, scrolling (364 px visible); the last row's
> (18 items) opens above from 8 px to just over its button; the detail page's header menu ends at
> 721 px; focusing *Delete Instance* (out of view) scrolls it into view, and scrolling inside the
> menu keeps it open. Arrow-key navigation inside menus was not checked (focus and Tab reach every
> item).

**Goal.** The instance row menu has up to ~17 items (*Create Snapshot* … *Delete Instance*).
Opened from a row in the middle or lower half of the window, it runs past the bottom edge and
the last items (*Rebuild*, *Delete*) can't be reached: scrolling the page closes the menu (by
design, item 13, because the fixed menu would drift from its button). Every item must be
reachable at any window height, with the mouse and with the keyboard.

**Cause.** `dialog::place_menu` positions the `position: fixed` list below the button, or above
it only when the **whole** list fits above (`r.top() - 4 - mh > 8`). A tall list that fits
neither way stays below and overflows; its `max-height: 70vh` (`.menu-list`) is larger than the
space left under a lower row.

**Implementation.**

- `place_menu`: measure the space below (`vh - r.bottom() - 12`) and above (`r.top() - 12`);
  open where the list fits, else on the side with more room, and set the list's `max-height`
  to that space (it already has `overflow: auto`, and scrolling inside an open menu doesn't
  close it, see `install_menu_dismissal`). Keep `left` clamped to the viewport too.
- Make the placement a pure function `menu_box(trigger: (top, bottom, right), menu: (w, h),
  viewport: (w, h)) -> (left, top, max_height)` so it can be tested without a browser: below
  when it fits; above when only that fits; the bigger side, capped, when neither fits; never
  above the viewport top.
- Keyboard: with the list scrollable, the focused item must scroll into view (`focus()` does
  it); check *Arrow* navigation reaches *Delete Instance*.
- Verify in the browser with a short window (e.g. 700 px high), the menu of the last
  instance row and of a row in the middle, and the detail page's header menu.

## 48. 🔒 Request boundary: same-origin check and safe IDs in API paths

> ✅ **Done (2026-10-26).**
>
> - **Same origin:** `server::same_origin_only` (axum `from_fn`, layered in `main.rs` before
>   `security_headers`) refuses with `403` and a warning log every request other than
>   `GET`/`HEAD`/`OPTIONS` that `server::same_origin` rejects: `Sec-Fetch-Site` must be
>   `same-origin` or `none`; without it, `Origin` (not `null`) must equal `[session]
>   public_url` (new, `MOONLIGHT_PUBLIC_URL`, normalised by `settings::origin_of`) or, unset,
>   the request's `Host`; no header at all is refused. **Open question settled:** browsers that
>   send `Sec-Fetch-Site` (all current ones) don't depend on `Host`, so a proxy only matters for
>   the `Origin` fallback, which `public_url` covers. Documented in `CONFIGURATION.md` and
>   `moonlight.conf.example`.
> - **Safe IDs:** `model::check_id` refuses empty, `.`, `..`, and `/ \ ? # %` or control
>   characters. `api.rs` calls it first in the 15 `get_*` readers that take an `id`/`name` and in
>   `run_instance_log`/`run_instance_console`; `run_action` calls `OsAction::check_ids`, which
>   walks the serialised action and checks strings under `id`, `*_id`, `*_ids`, `kind` (QoS rule
>   paths) and key pair `name`s (in Nova's path). Empty strings pass there: the action rejects a
>   missing required ID. `switch_project` already accepts only the user's projects.
>
> Tests: `writes_must_come_from_the_same_origin` (cross-site, same-site sibling, `Origin: null`,
> no headers, a proxy with and without `public_url`), `public_url_becomes_an_origin`,
> `check_id_tests` (bad characters; nested `*_id`, `*_ids` lists, key pair names, QoS kind,
> inside a batch, empty optional IDs), and the actions tests' `dry()` now asserts `check_ids`
> passes for every valid action (no false positives across all of them). Both clippy variants
> clean, 250/250 tests. Live on the dev server: a cross-site POST and a POST without headers get
> 403, a POST whose `Origin` matches `Host` and the browser's own same-origin POST reach the
> handler, reads are untouched (the app and the *Launch Instance* choices load), and
> `get_keypair` with `../os-hypervisors` is refused as `Invalid` before any OpenStack call.

**Goal.** Two gaps found in the security review (October 2026) at the browser↔server boundary,
both needed before `[writes] mode = on` is used by real users:

1. **Cross-origin requests.** Server functions that change state (`run_action`,
   `run_instance_log`, `run_instance_console`, `switch_project`, `switch_region`, `login`,
   `logout`) are protected only by the session cookie's `SameSite=Lax`. That blocks other
   *sites* but not another origin of the same site (a sibling subdomain under the same
   registrable domain), and it allows login CSRF (signing the victim into the attacker's
   account). Horizon has Django's CSRF token.
2. **IDs pasted into URL paths.** The SDK builds paths with `format!("servers/{id}")`
   without percent-encoding (e.g. `openstack-sdk-compute-0.22.8/src/v2/server/get_20.rs`), and so
   do our `JsonRequest` paths (`actions.rs`, trunks and port forwarding). An `id` holding `/`,
   `..`, `?` or `#` sends the request to another path of the same service. Method and token
   stay the user's, so OpenStack's policy still applies, but it sidesteps Moonlight's own
   gates (disabled plugins, the fixed set of endpoints in AGENTS.md §1.3).

**Implementation.**

- **Same-origin middleware** in `server/mod.rs`, next to `security_headers`, layered in `main.rs`: for
  every method other than `GET`/`HEAD`, accept when `Sec-Fetch-Site` is `same-origin` or
  `none`; without that header, accept when `Origin`'s host equals the request's `Host`; else
  `403`. Pure function `same_origin(method, &HeaderMap) -> bool` with tests (cross-site,
  same-site, missing headers, `Origin: null`). The login `ActionForm` posts natively without
  JavaScript, and browsers send `Origin` on those POSTs too, so it keeps working.
- **Open question:** behind a reverse proxy that rewrites `Host`, compare against a configured
  `[server] public_url` (new setting, `server/settings.rs`) instead. Decide when deploying.
- **Safe IDs**: `model::check_id(&str) -> Result<(), AppError>` rejecting empty values, `/`,
  `\`, `?`, `#`, `%`, control characters and the segments `.`/`..`. Call it:
  - in `api.rs` on every `id`/`name` argument of the `get_*` functions and the console ones;
  - in `run_action` through `OsAction::check_ids()`, which serialises the action to
    `serde_json::Value` and checks every string under a key that is `id`, ends in `_id` or `_ids`
    (so new variants are covered without a list to maintain). Keypair names go through
    `check_id` too (Nova's allowed set has none of those characters).
- Tests: `check_id` cases; `check_ids` catches a nested `port_id` in a launch spec and a list of
  `security_group_ids`; one `dry(...)` per kind proves a valid action still builds.

## 49. 🔒 Session and response hardening (secure cookies, headers, logout)

> ✅ **Done.** `[session] secure_cookies` defaults to `true`; then the cookie is
> `__Host-ml_session` (`session::cookie_name`). `decode` reads both names, so switching
> doesn't sign anyone out, and logout deletes both. `server::security_headers` (was
> `no_framing`): `X-Frame-Options`, CSP `frame-ancestors 'none'; object-src 'none'; base-uri
> 'self'`, `nosniff`, `Referrer-Policy: same-origin`, HSTS (1 year) only with secure cookies;
> pure `add_security_headers` tested. Logout: the user chose revocation **on by default**,
> `[session] revoke_on_logout = true`: `actions::revoke_token` sends `DELETE /v3/auth/tokens`
> (`X-Subject-Token`, a sensitive header that previews never show) through `Exec`, so only
> with `[writes] mode = on`; best effort, logged. In every mode `os::forget` puts the
> token's hash in the new `AppState::revoked` cache (24 h) and `session::current` refuses
> it: without that a copied cookie kept working, because cached scoped connections don't
> ask Keystone. Docs: `CONFIGURATION.md`, `moonlight.conf.example`, README, AGENTS.md §1.3
> (the one write outside `OsAction`). **Not tried live:** the Keystone revocation itself
> (logging out would end the user's session on the test cloud); check that `auth/tokens`
> resolves to `/v3/auth/tokens` on the next real logout (log line `logout` vs `token not
> revoked`). Browser: the new headers are on every response (`curl -I`); HSTS absent, as
> expected with the dev config's `secure_cookies = false`.

**Goal.** Deployment defaults that fail safe, from the security review (October 2026):

- `[session] secure_cookies` defaults to `false` (`server/settings.rs`, `Session::default`):
  deployed behind TLS without setting it, the session cookie (which carries the encrypted
  Keystone token) is also sent over plain HTTP. No HSTS either.
- Responses only carry `X-Frame-Options` and `frame-ancestors`: no `X-Content-Type-Options`,
  `Referrer-Policy`, `object-src` or `base-uri`.
- `logout` only clears the cookie: a copied cookie keeps working until the token expires
  (~1 h) or `timeout_minutes`. Horizon revokes the token on logout (`TOKEN_DELETION_DISABLED`
  defaults to `False`).

**Implementation.**

- `secure_cookies` defaults to `true`; `moonlight.conf.example` and `CONFIGURATION.md` say to set
  it to `false` for plain-HTTP development. When it is on, name the cookie `__Host-ml_session`
  (needs `Secure`, `Path=/`, no `Domain`; `session.rs` already sets these). Accept the old name
  once while reading, so a restart doesn't sign everybody out. **Check first:** Chrome and
  Firefox keep `Secure` cookies on `http://127.0.0.1`, Safari doesn't; the dev setup keeps
  `false` in the repo-local `moonlight.conf`.
- `no_framing` becomes `security_headers` (`server/mod.rs`): also `X-Content-Type-Options:
  nosniff`, `Referrer-Policy: same-origin`, CSP `frame-ancestors 'none'; object-src 'none';
  base-uri 'self'`, and `Strict-Transport-Security: max-age=31536000` only when
  `secure_cookies` is on. Keep `or_insert` so a header set earlier wins; extend its test. A
  strict `script-src` is out of scope (Leptos hydration uses inline scripts).
- **Revoke on logout**: `identity::v3::auth::token::delete` with the session token as
  `X-Subject-Token`, best effort (log a failure, clear the cookie anyway), and drop the token's
  entries from `connections`, `projects`, `capabilities`.
  **This is a mutating Keystone call**: AGENTS.md §1 forbids it against the production cloud. Ask
  the user how to gate it before building (proposal: new `[session] revoke_on_logout`, default
  `false`, sent through `Exec` so dry-run only previews it) and test it only on a test cloud.
- Tests: the defaults (`settings.rs`), the header set, the cookie name under each setting.

## 50. 🔒 Sign-in throttling and error details kept on the server

> ✅ **Done.** `server/throttle.rs`: failure counters in a `moka` cache whose TTL restarts on
> each failure; keys are hashes of `domain + username` (case-insensitive) and of the client
> address when `[log] client_ip_header` gives one. Only rejected credentials (401) count, not
> a Keystone that is down; success clears the username only. Blocked: new
> `ErrorKind::TooManyAttempts`, *Too many failed sign-ins* on the login page, Keystone not
> called. `[login] max_failures` (5, 0 = off) and `lockout_seconds` (300). Error details: the
> user chose hiding with an opt-in, `[ui] show_error_details = false`: `sfe` passes errors
> through `errors::public`, which reduces `detail` to the context (`GET servers/x`) and keeps
> kind, service and request ID; the log keeps the full text. Tests: throttle limits, window,
> off, key hashing; `public` with and without the setting; the defaults. Browser: a missing
> volume's *Technical details* now read `GET volume`. The throttle wasn't tried live (it needs
> failed sign-ins and a logout).

**Goal.** Two low-risk findings from the security review (October 2026):

- `login` passes every attempt straight to Keystone: nothing slows down password guessing
  beyond Keystone's own lockout (`[security_compliance] lockout_failure_attempts`), which many
  clouds leave off.
- `errors::classify` puts the SDK's full message in `AppError.detail`, which reaches the
  browser: internal endpoint URIs (`uri: https://nova…`) and service details. Horizon shows a
  generic message.

**Implementation.**

- Throttle in `api::login`: an in-process `moka` cache (like `config::AppState`) counting
  failures per `hash(username)` and per client address (`session::client_ip`, only when
  `[log] client_ip_header` is set, else per username only); after N failures in a window,
  answer `429`-style `AppError` without calling Keystone. Settings `[login] max_failures`
  (default 5) and `lockout_seconds` (default 300). The state is per process: say so in
  `CONFIGURATION.md`. Pure counter logic with tests (window expiry, success resets).
- Error detail: keep the full text in the log (`sfe` already logs it), and send the browser
  only `kind`, `service` and `request_id` plus a short context (`"GET servers/x"` without
  host). The friendly error page (item 14) already shows kind and request ID. **Open
  question:** operators may want the full detail in the UI; if so, add `[ui]
  show_error_details` (default `false`).

**Reviewed and left out:** the leaked `cookie_key` in an un-ignored `moonlight.conf.bak`
(fixed in `.gitignore`; rotating the key is the operator's job); `http://` console URLs (the
browser blocks mixed content on HTTPS pages); detail views that open another project's
resource by ID with an admin token (Nova/Neutron decide, same as Horizon).

## 51. Key pairs: show the *Type*, and a *Key Type* selector (SSH / X509)

> ✅ **Done.** Key pair reads (`fetch::keypairs_raw`, used by the list and the launch choices,
> and `keypair_detail`) send `compute 2.2`, the version that adds `type`; not 2.47, because
> from 2.35 the list pages with `limit`/`marker`, which `paged` doesn't follow there. *Import
> Public Key* has *Key Type* (*SSH Key* / *X509 Certificate*) and a help text; the key is
> checked against the type in the dialog and in `apply` (`model::check_public_key`), and
> `OsAction::KeyPairImport` gained `key_type`, sent as `type`. *Create Key Pair* stays
> SSH-only (the user's choice); its help says X509 must be imported. Tests: the choices show
> the real type, import bodies for both types, mismatches refused. Browser: the import dialog
> shows *Key Type* and its help; the test project has no key pairs, so the *Type* column
> wasn't seen with data.

**Goal.** Two gaps on Project › Compute › Key Pairs:

1. The *Type* column (`lists.rs`, `col(K::Type, …)`) and the detail page's *Type* row
   (`details.rs`) show `-`, reported on a newly created key pair. **Cause:** `fetch::keypairs`,
   the `ChoiceSet::KeyPairs` arm of `fetch::choices` and `fetch::keypair_detail` use
   `keypair::list_20` / `get_20`, which ask for compute microversion 2.0; Nova only adds `type`
   from **2.2** on. So it is every key pair, not only new ones (confirm in the browser), and
   the launch dialog's key pair choices fall back to a hard-coded `"ssh"`
   (`mapping::keypair_choices`).
2. *Import Public Key* and *Create Key Pair* offer no type. Horizon's import dialog has *Key Type*
   (*SSH Key* / *X509 Certificate*), and the public key field takes a PEM certificate for X509.

**Implementation.**

- Reads: send `fetch::compute_mv()` (`compute 2.47`, the version servers already use) on the
  three key pair calls, through `list_where!(…, |b| b.header(k, v))` and the matching header on
  `get_20`. `mapping::keypairs` / `keypair_detail` already read `type`. Test the mapping
  with a 2.2-shaped list (`{"keypairs": [{"keypair": {"name", "fingerprint", "type"}}]}`).
- Import: `OsAction::KeyPairImport { name, public_key, key_type: KeyType }` (new enum in
  `model.rs`, `Ssh | X509`, serde `ssh`/`x509`), sent as `create_210`'s `_type`
  (`m::Type::Ssh` / `m::Type::X509`). Dialog (`ops::import_keypair_dialog`): `Field::select`
  *Key Type*, *SSH Key* first, with the public key field's help switching text by type
  (`.when`). Check the text before sending: SSH starts with `ssh-`, `ecdsa-` or `sk-`; X509
  with `-----BEGIN CERTIFICATE-----` (`AppError::invalid`, also checked in `apply`).
- Generate: Nova stopped generating keys at 2.92, so X509 generation would mean a self-signed
  certificate built on the Moonlight server (`rcgen` crate, a new dependency) and a PEM private
  key in `ActionOutcome.secret`, like Ed25519 today. **Open question:** offer it, or keep
  *Create Key Pair* SSH-only and say so in its help text (X509 key pairs are rare and only used
  by Windows/cloudbase-init images). Proposal: SSH-only for now.
- Gating: the type field needs compute 2.2; every supported cloud has it, so no `needs` entry
  unless detection shows otherwise.
- i18n: `KeyType`, `SshKey`, `X509Certificate` and the two help texts, English and Spanish.
- Tests in `actions.rs`: `dry(KeyPairImport { key_type: X509, … })` body is
  `{"keypair": {"name", "public_key", "type": "x509"}}`; the existing SSH test gains
  `"type": "ssh"`; a mismatched key and type is rejected. Verify the list, the detail page and
  both dialogs in the browser **in dry-run**.

## 52. Server group detail page

> ✅ **Done (2026-10-26).** `ServerGroupDetailPage` (`pages/details.rs`, route
> `server_groups/:id`) with an *Information* card (Name, ID, Policy, Rules as `key = value`,
> Project ID, User ID) and a *Members* table (name linked to the instance, else the ID; Nova
> status; ID). Data: `fetch::server_group_detail` (2 calls: `server_group::get_21` with
> `compute 2.64`, plus the detailed server list, `soft`, since the brief list has no status) →
> `mapping::server_group_detail`, served by `api::get_server_group`. The list's name links to it.
> Header menu: `ops::server_group_detail_items`, whose delete dialog uses the new
> `Dialog::then_go("/project/server_groups")` (navigates only after a real write, before the
> data refetch, so the page doesn't flash "not found"). **Open question settled:** the instance
> page's *Information* card shows *Server Group*, found by membership (`mapping::group_of` over
> `os-server-groups`, now a 10th parallel call on the instance page) instead of raising server
> reads from 2.47 to 2.71. Tests: `server_group_detail_names_members_and_reads_rules` (2.64 and
> pre-2.64 JSON, a missing member) and the instance detail test asserts the group. Both clippy
> variants clean, 239/239 tests. Browser (ttcp-dev, *pokemon*): the list name opens the page
> (2 API · 0.65 s; *Soft Anti Affinity*, Rules `-`, empty members table), the delete dialog opens
> with the acknowledgement box and was cancelled, and the instance page shows *Server Group* `-`
> at 10 API · 0.84 s.
> **Not seen:** a group with members (none on ttcp-dev), a real delete's return to the list, and
> Horizon's labels (no Horizon tab). The key pair detail page has the same refetch-after-delete
> issue and could use `then_go` too.

**Goal.** On Project › Compute › Server Groups the name is plain text (`lists.rs`,
`ServerGroupsPage`, `<span class="strong">`): the only thing the list says about members is
their count, so there is no way to see *which* instances are in a group, or its rules. Make the
name a link to `/project/server_groups/:id`, a detail page like the key pair one:

- *Information* card: Name, ID, Policy (humanised, `i18n::server_group_policy`), Rules
  (`max_server_per_host`, compute 2.64+; `-` when none), Project ID, User ID.
- *Members* table: instance name (link to `/project/instances/:id`; ID when the instance is
  gone or unnamed), status, and the ID; empty state when the group has no members.
- Header actions: the row menu (`ops::server_group_items`, *Delete Server Group*), which must
  go back to the list after deleting.
- Link the group from wherever it is mentioned (AGENTS.md §4 step 7): the instance detail page
  could show *Server Group* in its *Information* card. Nova only returns `server_groups` on a
  server from **2.71**, and server reads use 2.47 (`fetch::COMPUTE_MICROVERSION`), so either
  raise that version (check nothing else changes shape between 2.47 and 2.71) or find the group
  by membership in the group list. **Open question**, settle when implementing; the detail page
  doesn't need it.

Check how Horizon presents a server group (read-only, in the shared Horizon tab) and keep the
same labels.

**Implementation.** The read-only recipe (AGENTS.md §4):

- Model `ServerGroupDetail { group: ServerGroup, rules: Vec<(String, String)>, project_id,
  user_id, members: Vec<GroupMember { id, name: Option<String>, status: Option<String> }> }`.
- `mapping::server_group_detail(&Value, &[Value] /* servers */)`, tested with 2.64-shaped JSON
  (`policy` + `rules`) and older JSON (`policies`, no `rules`), and a member missing from the
  server list.
- `fetch::server_group_detail(os, id)`: `compute::v2::server_group::get_21` with the
  `openstack-api-version: compute 2.64` header (so `policy`/`rules` come back), in parallel with
  `servers_brief` wrapped in `soft()` for the member names.
- `#[server(input = GetUrl)] get_server_group(id)` in `api.rs` using `ctx()`.
- `ServerGroupDetailPage` in `pages/details.rs` (`DetailHeader`, `Card`/`Kv`, `DataTable`),
  route `server_groups/:id` in `app.rs`, list column switched to `link(...)`.
- i18n: `Rules`, `MaxServerPerHost`, `Members` (if not already there), `NoMembers`, both
  languages. Verify in the browser in dry-run (the delete dialog opens; don't submit).

## 53. 🐞 FIX: *Create Load Balancer* fails without a pool name; *— None —* listed twice

> ✅ **Done.** The wizard's *Pool* step has a required *Name* (`pool_name`, prefilled `pool-1`),
> sent as the default pool's `name`; `LbCreateSpec::check` refuses an unnamed or blank default
> pool, so `run_action` rejects it too, not only the dialog. The duplicate *— None —* came from
> `ops::none_or` / `static_refs(…, true)` adding an empty choice that `Combo` already adds to
> every optional select: `none_or` is gone, `static_refs` takes no flag. That also fixes *Edit
> Pool* (*Session Persistence*), *Edit Listener* (*Default Pool*) and *Create Pool*
> (*Listener*). Tests: `load_balancer_wizard_builds_one_spec_and_skips_what_is_switched_off`
> (name sent, field required with its default, no empty static choice, empty name refused) and
> `load_balancer_wizard_is_one_fully_populated_request` (unnamed and blank pool rejected in
> dry-run). Clippy clean on both targets; 223 tests pass. **Not checked in the browser**: the
> dev server ran with `[writes] mode = "on"`.

**Goal.** Reported in use: *Create Load Balancer* with a pool fails unless the pool has a name.
The wizard had no pool name field, so the default pool was always unnamed, and Octavia's
single-call create (one request with listener, pool, members and monitor) rejected it. The
*Session Persistence* select also listed *— None —* twice.

**Implementation.** `ops::create_load_balancer_dialog` (new `pool_name` field in the *Pool*
step), `model::LbCreateSpec::check` (name required with a pool), `ops::static_refs` and the
selects that used `none_or`.

## 54. Load balancers to octavia-dashboard parity: members, listener and pool options, TLS, L7

> ✅ **Done (2026-10-27), all five slices.** **Slice 1, Members: done (2026-10-26).** A members editor,
> `components/member_rows.rs` (`dialog::Kind::MemberRows`, `Field::member_rows`), laid out like
> Horizon's *Pool Members* step (compared with it open on ttcp-dev, read only):
>
> - *Allocated Members* (collapsible, with a count): a table of IP Address, Subnet, Port and
>   Weight with *Remove*. A chevron opens a details row with Monitor Address, Monitor Port,
>   *Admin State Up* and *Backup* (Yes / No) and Name. *Add external member* adds a row whose IP
>   is typed and whose subnet is a `Combo` over the new `ChoiceSet::LbMemberSubnets` (subnets of
>   the project's own, shared and external networks, by name: the same four Horizon lists),
>   blank until picked and required (`MemberRow::spec`). Instance addresses and existing members
>   show their address and subnet name as text (`MemberRow.typed` is false: changing an
>   existing member's address would replace it).
> - *Available Instances* (collapsible): a filter box and a Name / IP Address table with *Add*
>   per address (`ChoiceSet::LbMemberTargets`, whose choices now carry `[instance, ip, subnet
>   name]` cells). As in Horizon, an added instance stays listed, so the same address can be a
>   member again on another port.
>
> One difference on purpose: new rows start on the listener's port (the field named by
> `port_from`; else the first row's, else 80) where Horizon leaves it empty. The value is a JSON
> list of `model::MemberRow` (numbers kept as text while typing); `model::member_specs` checks
> each row (`MemberRow::spec` → `LbMemberSpec::check`) and refuses an address:port listed
> twice (Octavia's member key, also in `LbCreateSpec::check`). `LbMemberSpec` gained
> `monitor_address`, `monitor_port`, `admin_up`; `LbMember` maps `monitor_address` /
> `monitor_port`. Where it is used:
>
> - *Create Load Balancer*: the *Members* step is the editor (the shared *Member port* and
>   *Weight* fields are gone).
> - *Edit Members* (pool row menu, `ops::pool_members_dialog`): starts from the pool's members
>   (`MemberRow::from_member`, so weight, backup and monitor settings are sent back unchanged)
>   and sends `OsAction::PoolSetMembers`, Octavia's batch `PUT /lbaas/pools/{id}/members`
>   (SDK `pool::member::replace`). It is destructive (`danger`, an intro saying the list
>   replaces the pool's) and the editor lists live, under *Saving deletes these members:*, the
>   members a save removes (`model::removed_members`, matched by address and port).
> - *Add Member* takes an *External address* (IP + subnet) as well as an instance address; *Add*
>   and *Edit Member* set the monitor address/port. `MemberUpdate` is now a JSON request (not
>   `member::set`) so an emptied monitor address/port is sent as `null`.
>
> One `member_fields!` macro fills the three SDK member builders (create body, `member::create`,
> `member::replace`). Tests: `member_rows_tests` (rows → specs, bad rows, duplicates, round trip,
> removals), `pool_members_are_replaced_in_one_batch_request` and the updated wizard and
> `MemberUpdate` bodies (`actions.rs`), `edit_members_starts_from_the_pool_and_sends_one_batch`,
> `add_member_takes_an_external_address` and the wizard test with per-row ports and an external
> row (`ops.rs`), monitor fields in the load balancer mapping test. Both clippy variants clean,
> 246/246 tests. Browser (ttcp-dev, writes on, so nothing submitted), next to Horizon's wizard
> on the same step with the same picks: *Add* on an instance and *Add external member* give the
> same two rows, the details row has Horizon's fields in its order, the external subnet lists the
> same four subnets, dark mode reads well, no console errors. **Not seen in the browser:** *Edit
> Members* and *Add Member* (no load balancer on ttcp-dev; covered by the `ops.rs` tests), and
> the request preview (it needs a submit, and writes are on). An emptied monitor field is
> omitted from the batch, and whether Octavia then keeps or clears it is unverified: clearing a
> monitor goes through *Edit Member*, which sends `null`.
>
> **Slice 2, listener and pool options: done (2026-10-27).** `model::LbListenerOptions` (the
> four timeouts in ms, `insert_headers` from `LB_INSERT_HEADERS`, `allowed_cidrs` as
> `Option<Vec>`: `None` = not offered, never sent) is `LbListenerSpec::options` and
> `ListenerUpdate::options` (`None` = leave alone); `LbPoolSpec` and `PoolUpdate::tls` carry
> `tls_enabled` and `tls_ciphers`. Checks: `LbListenerOptions::check` (timeouts ≤ `i32::MAX` ms,
> since the SDK takes `i32` although Octavia allows a year; headers known and only on HTTP
> listeners; CIDRs parse with `prefs::Cidr`) and `model::check_pool_tls` (no TLS on UDP, ciphers
> only with TLS, colon-separated). Requests: macros `listener_options!` and `pool_tls!` fill the
> wizard body, `listener::create` and `pool::create`, sending only what is set; the JSON
> `ListenerUpdate` sends cleared values as `null` / `{}` / `[]` (Octavia's "back to default"),
> headers only for HTTP, CIDRs only when offered; `PoolUpdate` sends `tls_enabled` only when
> offered and ciphers only when set (they can't be cleared back to the default from the dialog).
> Gating: `Capabilities::lb_mv`, detected from the `load-balancer` endpoint's version (`v2.26`
> on ttcp-dev), and `Requires::LbMv` with `needs::LB_TIMEOUTS` (2.1), `LB_POOL_TLS` (2.8),
> `LB_ALLOWED_CIDRS` (2.12) and `LB_POOL_CIPHERS` (2.15); `lists::ModulesCard` shows it. UI:
> `ops::listener_option_fields` puts them under an *Advanced options* box (open when the
> listener has any), in octavia-dashboard's order and labels (read from its templates on
> ttcp-dev's Horizon); *Insert Headers* only for HTTP; `pool_tls_fields` adds *TLS Enabled* and
> *TLS Cipher String*. In the wizard's Listener and Pool steps and in *Create/Edit Listener* and
> *Create/Edit Pool*; `LbListener::options` and `LbPool::tls_*` (mapping `listener_options`)
> prefill the edits. Differences on purpose: the box (octavia-dashboard always shows the
> fields) and empty timeouts with the default in the help text (it prefills 50000 / 0 / 5000 /
> 50000 and always sends them). Tests: `listener_and_pool_options` (actions),
> `lb_option_tests` (model), `listener_options_read_headers_timeouts_and_cidrs` (mapping),
> `listener_and_pool_dialogs_carry_the_advanced_options` (ops). Browser (ttcp-dev, nothing
> submitted): the box shows the 4 timeouts, the 3 headers and Allowed CIDRs; choosing TCP
> hides the headers; the Pool step shows *TLS Enabled*, then *TLS Cipher String*; no console
> errors. **Not seen:** the edit dialogs (no load balancer on ttcp-dev; covered by the `ops.rs`
> test) and the request preview (it needs a submit).
>
> **Slice 3, TLS termination: done (2026-10-27).** Decided
> with the user: offered only when the `key-manager` plugin is enabled (and Barbican is in the
> catalog), `needs::LB_TLS_TERMINATION` = `needs::KEY_MANAGER`; Octavia should have Barbican
> access by default, to be confirmed together. `model::LB_TLS_PROTOCOL` (`TERMINATED_HTTPS`) is
> added to the protocol list by `ops::listener_protocols` when that holds; its pool is HTTP
> (`pool_protocol_for`). `LbListenerSpec` gained `default_tls_container_ref` and
> `sni_container_refs`, `LbListenerOptions::tls_ciphers` (Octavia 2.15), `ListenerUpdate::tls`
> `(certificate, SNI)`; `check_listener_tls` (a certificate required for and only for
> `TERMINATED_HTTPS`, Barbican URLs) and `lb_inserts_headers` (HTTP and TERMINATED_HTTPS).
> `OsAction::plugins` adds `KeyManager` for TLS listeners, and `get_choices` checks both
> plugins for the new `ChoiceSet::LbCertificates` (`mapping::lb_certificate_choices`: like
> octavia-dashboard, `certificate` containers holding a certificate and a private key, then
> opaque secrets not in one, labelled with the certificate's expiry). Macro
> `listener_certificates!` fills both SDK builders; the JSON update sends the refs. UI
> (`ops::listener_certificate_fields`): *Certificate* (required) and *SNI Certificates* after the
> port when the protocol is TERMINATED_HTTPS, in the wizard and *Create Listener*; *Edit
> Listener* offers them for such listeners; *TLS Cipher String* (`listener_ciphers`) under
> *Advanced options*. Tests: `tls_terminated_listeners_carry_their_certificates` (actions),
> `lb_certificates_are_complete_containers_and_loose_bundles` (mapping),
> `listener_certificates_belong_to_terminated_https` (model). Browser on ttcp-dev: with the
> user's go-ahead, a self-signed test certificate (CN `moonlight-test.example`, 30 days) was
> stored through Moonlight's Key Manager as secrets `moonlight-test-cert` (certificate) and
> `moonlight-test-key` (private) and container `moonlight-test-tls` (certificate); the wizard
> then offers TERMINATED_HTTPS, shows the certificate field and lists `moonlight-test-tls` (the
> key secret correctly not offered on its own). End to end, with the user: the wizard created
> `moonlight-tls-test` (VIP `route-1-subnet-1`, listener `https` TERMINATED_HTTPS:443 with
> `moonlight-test-tls`, HTTP pool `pool-1`, no members or monitor) in one `POST
> /lbaas/loadbalancers` whose preview carried `default_tls_container_ref`; it went from
> PENDING_CREATE to ACTIVE / ONLINE in about 3 minutes and the listener is ONLINE / ACTIVE, so
> Octavia reads Barbican containers with no ACL step. *Edit Listener* prefills the certificate
> and the default pool; Octavia reports its default timeouts (50000…) and cipher string, which
> the edit then shows as values. The load balancer and the test secrets are kept on ttcp-dev
> for slice 4. Small follow-up: the port stays 80 when TERMINATED_HTTPS is picked
> (octavia-dashboard leaves it empty); suggest 443.
>
> **Slice 4, L7 policies and rules: done (2026-10-27).** Model: `LbL7Policy` / `LbL7Rule`
> (`LoadBalancerDetail::l7policies`), specs `LbL7PolicySpec` (`check`: a pool for
> `REDIRECT_TO_POOL`, an http(s) URL for `REDIRECT_TO_URL`, position ≥ 1; `targets` keeps only
> the action's) and `LbL7RuleSpec` (`check`: a value, a key exactly for HEADER / COOKIE,
> FILE_TYPE with EQUAL_TO or REGEX), with octavia-dashboard's choices `LB_L7_ACTIONS`,
> `LB_L7_RULE_TYPES`, `LB_L7_COMPARE_TYPES`. Actions `L7PolicyCreate` / `L7RuleCreate` (SDK
> `l7policy::create`, `l7policy::rule::create`), `L7PolicyUpdate` / `L7RuleUpdate` (JSON, so
> the unused redirect target and a removed key are `null`; an emptied position keeps the
> current one), `L7PolicyDelete` / `L7RuleDelete`; `load-balancer` plugin. Fetch
> (`load_balancer_detail`): policies **by listener** in the second round, then each policy's
> rules, all spawned and counted. Not by the session's `project_id`: a policy belongs to its
> load balancer's project (Octavia sets it from the listener), and an admin can open another
> project's load balancer. On ttcp-dev, after signing in again, the session was scoped to
> another project (`317cb856…`, most likely `admin2`, the first in the list) while the load
> balancer and the policy are in `pokemon` (`1634f5…`), so the project-filtered list was empty.
> For the same reason the detail now fetches each pool's health monitor by its ID
> (`healthmonitor::get`, `healthmonitor_id` of the pools) instead of the session project's
> monitors, so an admin sees another project's monitors too (asked by the user). Not seen in
> the browser: no load balancer with a monitor exists on ttcp-dev now.
> Page: an *L7 Policies* tab on the load balancer detail (octavia-dashboard has them on a
> listener page, which Moonlight doesn't have): a policies table (name, listener, position,
> action, target, rules, status, admin state; *Create L7 Policy* when an HTTP or
> TERMINATED_HTTPS listener exists, `ops::l7_listeners`) and an *L7 Rules* table below
> (*Add L7 Rule* with a policy choice, also in each policy's menu with the policy preset).
> Dialogs `ops::l7_policy_dialog` (redirect pool / URL by action) and `ops::l7_rule_dialog`
> (*Key* for HEADER / COOKIE only). Tests: `l7_policies_and_rules` (actions),
> `l7_dialogs_build_policies_and_rules` (ops), the L7
> part of `load_balancer_detail_joins_listeners_pools_members_and_monitors` (mapping). On
> ttcp-dev with `moonlight-tls-test`: created policy `moonlight-test-redirect`
> (REDIRECT_TO_URL `https://www.example.com/` on the TERMINATED_HTTPS listener) and a PATH
> STARTS_WITH `/old` rule from the policy's menu; both went ONLINE / ACTIVE; *Edit L7 Policy*
> prefills everything; *Delete L7 Policy* worked, then the load balancer was deleted
> (cascade). The page has 13 calls with one listener and one policy. **Not done:** deleting
> container `moonlight-test-tls` and secrets `moonlight-test-cert` / `moonlight-test-key` (the
> session's permission check refused the delete; the user removes them). Follow-up: the
> detail page doesn't refresh while a policy or rule is PENDING (a reload shows ACTIVE).
>
> **Slice 5 and the follow-ups: done (2026-10-27).** The user dropped the provider select (no
> external providers on their clouds), so the wizard's details step gains only *Availability
> Zone* (`ChoiceSet::LbAvailabilityZones`, `mapping::lb_az_choices`: enabled Octavia zones by
> name) and *Enable Admin State*. The VIP subnet uses the new `ChoiceSet::LbVipSubnets`: the
> project's subnets and shared networks' (`subnets?shared=true`), like Horizon. *Admin State Up*
> on every create: `LbCreateSpec`, `LbListenerSpec`, `LbPoolSpec` and `LbMonitorSpec` gained
> `admin_up` (serde default `true`), sent only when off so default bodies are unchanged; boxes
> in the wizard's four steps, *Create Listener* / *Create Pool* (the existing edit box now also
> on create) and *Create Health Monitor* (`ops::admin_up_of`). Follow-ups: `ops::suggest_port`
> moves the listener port 80 ↔ 443 with HTTPS / TERMINATED_HTTPS (wizard and *Create
> Listener*), keeping a typed port; `model::lb_pending` and `LoadBalancerDetail::busy` make the
> load balancer list and detail page poll while anything is PENDING_* (*Updating…*). Tests:
> `wizard_sends_the_zone_and_admin_state_down` (actions), `lb_zones_are_the_enabled_ones_by_name`
> (mapping), `the_port_follows_the_protocol_until_typed` (ops),
> `a_pending_part_makes_the_load_balancer_busy` (model). On ttcp-dev (writes allowed by the
> user): the VIP list adds `public-dummy-alh1` and `t2c-cert-al-service-tenant`; zone `alh1`
> listed; `moonlight-test-monitor` created in `alh1` with an HTTP monitor; the list polled
> through PENDING_CREATE to ACTIVE / ONLINE without a reload; the detail's *Health Monitors*
> tab and the pool row show `moonlight-test-hm` (fetched by ID); *Create Listener* has *Enable
> Admin State* and moves to 443 for TERMINATED_HTTPS; then the load balancer was deleted.
> Still on ttcp-dev from slice 3: container `moonlight-test-tls` and secrets
> `moonlight-test-cert` / `moonlight-test-key`, for the user to delete.

**Goal.** Item 5 (slice 2) and item 53 give a working *Create Load Balancer* wizard and edit
dialogs, but only the basics: one port and weight for every member, members only from
instance addresses, no listener or pool options beyond protocol, port, algorithm and
persistence, no HTTPS termination and no L7 rules. Bring them to what octavia-dashboard offers
today (checked against its `master` source, October 2026:
`static/dashboard/project/lbaasv2/workflow/model.service.js` and `api/rest/lbaasv2.py`):

- **Load balancer**: name, description, VIP subnet and address, flavor, availability zone,
  provider, admin state.
- **Listener**: protocol (`HTTP`, `HTTPS`, `TCP`, `TERMINATED_HTTPS`, `UDP`, `SCTP`), port,
  connection limit, admin state; *Advanced*: the four timeouts (`timeout_client_data`,
  `timeout_member_connect`, `timeout_member_data`, `timeout_tcp_inspect`), `insert_headers`
  (`X-Forwarded-For`, `X-Forwarded-Port`, `X-Forwarded-Proto`), `allowed_cidrs`, and
  `tls_ciphers` (only for `TERMINATED_HTTPS`).
- **Pool**: name, description, algorithm, session persistence (+ cookie name for
  `APP_COOKIE`), admin state, `tls_enabled` (re-encrypt to the members) with `tls_ciphers`.
  For `TERMINATED_HTTPS` the pool protocol is `HTTP`.
- **Members**: a table, one row per member, each with its own port, weight, `backup`,
  `monitor_address` / `monitor_port`, admin state and name. Rows come from instance
  addresses (*Allocated / Available*) **and** external addresses typed by hand (IP + subnet),
  for back ends that aren't instances in this project. Editing a pool's members is one diff
  (add new, delete removed), like octavia-dashboard's `update_pool`.
- **Health monitor**: as today, plus admin state.
- **Certificates** (`TERMINATED_HTTPS` only, needs `key-manager` in the catalog): pick the
  listener's certificate from Barbican. octavia-dashboard lists certificate containers that
  have both `certificate` and `private_key`, plus opaque secrets (PKCS#12 bundles) not already
  in a container, each with its name and expiry; the first one becomes
  `default_tls_container_ref`. It sends no SNI list (`sni_container_refs` is always `None`);
  Moonlight could allow extra certificates as SNI.
- **L7 policies and rules** on a listener: policy (name, action `REDIRECT_TO_POOL` /
  `REDIRECT_TO_URL` / `REJECT`, position, redirect pool or URL) and its rules (type,
  compare type, key, value, invert). octavia-dashboard has them on the listener detail, not
  in the creation wizard.
- **VIPs on shared networks' subnets** (left over from item 5): the subnet choice for the VIP
  should include subnets of shared networks, as Horizon's does.

**Where Moonlight differs on purpose.** octavia-dashboard creates the load balancer, then waits
for `ACTIVE` in a background thread before creating the listener, pool, each member and the
monitor one by one (`poll_loadbalancer_status` chain); a failure halfway leaves a partial load
balancer. Moonlight keeps one fully populated `POST /lbaas/loadbalancers` (all or nothing; no
server-side polling thread). Octavia accepts every field above in that request, nested under
`listeners[].default_pool` (the SDK's `loadbalancer::create` builders have them all). Its
fields not offered by octavia-dashboard (`tls_versions`, `alpn_protocols`, HSTS, client
authentication) stay out unless asked for.

**Implementation**, in slices (each is shippable on its own, dry-run tested):

1. **Members.** A dialog field for rows of `(target, port, weight, backup, monitor address,
   monitor port)`: a new `dialog::Kind::Rows` (like `KeyValue`, value a JSON list) or an
   extension of `Pick` with per-row inputs; decide when building. External rows take an IP and
   a subnet (`ChoiceSet::Subnets`). `LbMemberSpec` gains `monitor_address`, `monitor_port`,
   `admin_up`; `member_dialog` accepts an external address too. Editing the member list: new
   `OsAction::PoolSetMembers { pool_id, members }` with Octavia's batch update,
   `pool::member::replace` (`PUT /lbaas/pools/{id}/members`: matches existing members by
   address and port, creates the new ones and **deletes the ones left out**, so it is a
   destructive dialog that lists the removals). Tests: per-row ports in the wizard body,
   external member, the batch body.
2. **Listener and pool options.** `LbListenerSpec` / `LbPoolSpec` gain the fields above;
   `Lb*Spec::check` validates them (timeouts ≥ 0, CIDRs parse, headers only for HTTP-based
   protocols, ciphers only with TLS). Dialog: an *Advanced* group (`.when("advanced",
   "true")`) in the wizard steps and in `listener_dialog` / `pool_dialog`. `ListenerUpdate` and
   `PoolUpdate` are JSON requests already: add the fields there. Gate by the Octavia API
   version (timeouts 2.1, `tls_enabled` 2.8, `allowed_cidrs` 2.12): detection doesn't read
   Octavia's version yet, so add `Capabilities::lb_mv` in `os::capabilities` (version document
   of the `load-balancer` endpoint) and `Requires::LbMv(major, minor)` in `model::needs`.
3. **TLS termination.** `TERMINATED_HTTPS` in `LB_PROTOCOLS` only when `key-manager` is in the
   catalog (`Requires::Service("key-manager")`). New `ChoiceSet::LbCertificates`: Barbican has
   no crate in the SDK, so raw `JsonRequest::get` calls (GET only, `fetch.rs`) to
   `/v1/containers?type=certificate` and `/v1/secrets?secret_type=opaque`, merged like
   octavia-dashboard, with the expiry in the choice's cells. `default_tls_container_ref`
   (+ optional `sni_container_refs`) in the listener spec and edit dialog. **Open
   questions:** does the cloud's Octavia use the `barbican_acl` certificate manager (Octavia
   then grants itself read access), or must the user add an ACL first? Check on the test cloud
   before promising it works. Creating certificates/secrets belongs to the Key Manager panels
   (item 55), not here.
4. **L7 policies and rules.** Listener detail (or an *L7 Policies* tab on the load balancer
   detail): list via `load_balancer::v2::l7policy` (+ its rules), create/edit/delete
   `OsAction`s with dry-run tests; position, action-dependent fields with `.when`.
5. **Small ones.** VIP subnets of shared networks (`ChoiceSet::Subnets` variant or a
   `LbVipSubnets` set using `merge_by_id` like the network list); availability zone and
   provider selects in the details step (`load_balancer::v2::availability_zone`,
   `provider`); admin state everywhere.

Verify each slice in the browser **in dry-run only**, checking the request preview against the
bodies above.

## 55. Key Manager (Barbican): Secrets and Containers panels

> ✅ **Done.** Opt-in plugin `key-manager` (`model::Plugin::KeyManager`, `needs::KEY_MANAGER`):
> a *Key Manager* group (the label the user chose over *Barbican*) with *Secrets* and
> *Containers* (`components/nav.rs`), refused by every server function unless enabled.
> Requests are `JsonRequest::key_manager` (`ServiceType::Other("key-manager")`, paths prefixed
> with `v1/`, no version discovery: the SDK then uses the catalog URL as is; a catalog that
> lists Barbican with `/v1` already is not supported). Lists page with `limit`/`offset` until
> `total` (`fetch::km_all`, `mapping::next_offset`, 100 per page, at most 50 pages); IDs come
> from refs (`mapping::ref_id`). Pages: lists in `pages/lists.rs` (expiration flagged within 30
> days or past, `model::expiry`), details in `pages/key_manager.rs` (secret: attributes, ref,
> `read` ACL, consumers or "not reported" where the API is missing; container: secrets by role
> linked to their pages, consumers). Writes: `SecretCreate` (text or pasted base64, checked
> before sending; empty payload = metadata only), `SecretDelete` (the detail page's dialog
> lists the consumers, the row and bulk ones warn), `ContainerCreate` (`ChoiceSet::Secrets`
> gives refs; roles per type checked on the server), `ContainerDelete` (says the secrets stay).
> *Show Payload* behind `[key_manager] allow_payload` (default off, the user's choice):
> `get_secret_payload` is a POST with `Cache-Control: no-store`, asks Barbican in the secret's
> content type, base64 for binary, logs only that it was read. Sensitive text is
> `model::Hidden` (no `Debug`, `zeroize` on drop, also in the browser); `JsonRequest` bodies
> wipe their `SECRET_KEYS` values on drop, `payload` is masked in previews. Tests: mappers
> (refs, two-page offsets, missing names, `null` dates, ACL defaults), dry-run bodies of the
> four actions, masking and wiping, expiry, container roles, settings. **Lesson:** the first
> detail pages, one large nested `view!` with tables in `match` arms, hung `rustc` for both
> targets (AGENTS.md §6); small components with columns built outside `view!` fixed it.
> **Verified on ttcp-dev** (project admin2, writes on): the user stored a text secret and a generic
> container through Moonlight (`failed=0`, the log names only the action); Secrets list 1 call 0.06
> s, secret detail 3 calls 0.55 s (consumers API present, empty), Containers list and detail 2 calls
> 0.04 s, the container's secret linked by role; the pages send only GETs. `v1/` on the unversioned
> catalog URL works. Not tried: *Show Payload* (`allow_payload` off), certificate/RSA containers,
> deletes.
> **Follow-up (user review):** *Show Payload* now asks first (a modal warning that the payload is
> sensitive; only confirming fetches it), the card sits in the card grid, and *Hide Payload* works:
> the card is one `Reveal` state (closed, confirm, loading, shown, failed) in its own `.payload`
> body instead of the `Card`'s `<dl class="kv">`; the old version's exact cause was not pinned down.
> *Store Secret* has help text on every field (type, format, algorithm, bit length, mode,
> expiration). Verified in the browser: modal, cancel, confirm, hide.
> **Left:** a file picker for binary payloads; orders (item 58), ACL editing (item 75); quotas
> and CAs are out of scope.

**Goal.** A *Key Manager* panel group with *Secrets* and *Containers*, for clouds that run
Barbican (`key-manager` in the catalog). Users store certificates, keys and passphrases there
and other services consume them: Octavia's `TERMINATED_HTTPS` listeners (item 54, slice 3),
Cinder encrypted volume types, Nova/Glance image signing. The production Horizon has no Key
Manager panel (item 5's review), so this is for other clouds; build it before item 54's TLS
slice, which needs certificates to pick from.

**About the reference plugin.** [barbican-ui](https://github.com/openstack/barbican-ui)
(`master`, September 2026) is **not a working implementation**. It is the Horizon plugin
cookiecutter, never filled in: its API client (`barbican_ui/api/client.py`) never calls
Barbican and keeps records in an in-memory dict (`STUB_DATA`), and the table, detail and form
still use the template's sample attributes (`size`, `temperature`, `base`, `flavor`,
`topping`). Take only its **layout**:

- a panel group of its own (`PANEL_GROUP = 'barbican'`) with one panel, *Secrets*;
- an Angular registry table, name linked to the detail page, sorted by name, with a row
  drawer (summary) and *Created* / *Updated* columns;
- a detail page with property groups (identity; attributes; ID and dates);
- actions: *Create* (a workflow with an info step), *Update*, *Delete* (also bulk).

The fields, filters and actions come from the **Barbican v1 API** instead. Keep Horizon's
naming: Horizon's own docs and octavia-dashboard call the service *Key Manager*. **Open
question:** label the group *Key Manager* (proposal) or *Barbican* like the plugin.

**What the user gets.**

- *Secrets* list: Name (ID when unnamed), Type (`symmetric`, `public`, `private`,
  `passphrase`, `certificate`, `opaque`), Algorithm / bit length / mode, Content type,
  Status, Expiration (warning style when within 30 days, red when past), Created. Search by
  name; filter by type.
- Secret detail: every attribute, the secret's `secret_ref`, its ACL (users with read access,
  `project-access`) and its consumers (who uses it: e.g. an Octavia listener).
- *Store Secret*: name, type, payload (text, or file for binary; base64 sent with
  `payload_content_encoding: base64`), content type, algorithm, bit length, mode, expiration.
  *Delete Secret* (bulk too), a destructive dialog listing the secrets **and their
  consumers**: deleting a secret in use breaks the consumer.
- *Containers* list and detail: Name, Type (`generic`, `certificate`, `rsa`), the secrets in
  it by role (`certificate`, `private_key`, `intermediates`, `private_key_passphrase`, linked to
  their detail), consumers. *Create Container* (pick secrets per role; for `certificate` the
  roles Octavia needs) and *Delete Container* (the secrets stay; say so in the dialog).
- Not now: orders (asymmetric key generation by Barbican), quotas, editing ACLs (show them
  read-only first), CAs.

**Implementation.**

- Opt-in plugin like Octavia and Heat (AGENTS.md §4): `model::Plugin::KeyManager`
  (`key-manager`), panels `requires` `Requires::All(&[Requires::Plugin(KeyManager),
  Requires::Service("key-manager")])` in `components/nav.rs`, `plugin_enabled(p)?` in every
  server function, its actions in `OsAction::plugins`.
- No SDK support: `openstack_sdk_core` has no `ServiceType` for it (use
  `ServiceType::Other("key-manager".into())`) and there is no Barbican API crate. Reads are
  `JsonRequest::get` in `fetch.rs` (GET only), writes `JsonRequest::new` through `Exec`. Check
  version discovery: Barbican's catalog endpoint is often unversioned (`https://…:9311`); if
  `discover_service_endpoint` can't handle `Other`, prefix paths with `v1/`.
- **Pagination differs from the rest of OpenStack**: `limit` / `offset` (not `marker`), default
  `limit` is **10**, and the response carries `total` and `next`. A small helper in `fetch.rs`
  loops on `offset` until `total`; a mapper test with a two-page response.
- IDs: Barbican returns `secret_ref` / `container_ref` URLs; the ID is the last path segment
  (`mapping::ref_id`, tested with and without a trailing slash).
- Reads: `GET v1/secrets`, `v1/secrets/{id}` (metadata only), `v1/secrets/{id}/acl`,
  `v1/secrets/{id}/consumers` (newer Barbican; `soft()` when missing), `v1/containers`,
  `v1/containers/{id}`. Models `SecretRow`, `SecretDetail`, `ContainerRow`,
  `ContainerDetail`; pure mappers with Barbican-shaped JSON (missing name, `expiration: null`,
  `content_types: {"default": …}`).
- Writes: `OsAction::{SecretCreate, SecretDelete, ContainerCreate, ContainerDelete}` with
  dry-run tests asserting the exact bodies. `payload` must be added to `SECRET_KEYS` in
  `actions.rs` so request previews mask it, and the payload must never be logged.
- **Reading a payload** (`GET v1/secrets/{id}/payload`) puts secret material in the browser.
  **Open question:** offer *Show / Download Payload* at all? Proposal: behind
  `[key_manager] allow_payload` (default `false`), fetched only on click, shown once like
  `ActionOutcome.secret`, never cached.
- i18n for every label (types and roles humanised), both languages. Verify in the browser
  **in dry-run only** on a cloud with Barbican; the production cloud has none.

## 56. Images list: no *Owner* column; a row drawer with the image's metadata, as Horizon

> ✅ **Done (2026-10-26).** `DataTable` has an optional `drawer: Option<DrawerFn<T>>` prop
> (`components/table.rs`): a first column with a chevron `<button aria-expanded>` (label *Show
> details* / *Hide details*; 12 px, `--ink-3` at 70 % opacity, turns down when open: the user
> asked for it to be subtle) and, for an open row, a `<tr class="drawer">` spanning every column.
> Open drawers are kept by row index in an `RwSignal`, so a sort keeps them; an `Effect` closes the
> ones the filter hides (`retain_visible`), and a refetch rebuilds the table, closing all. Each
> drawer is its own reactive block, so a toggle doesn't re-render the table and keeps keyboard
> focus. `list_page!` takes `drawer = fn` (like `busy = …`). The Images list drops the *Owner*
> column and passes `lists::image_drawer`: **metadata only** (custom properties sorted by key, or
> *No metadata.*; empty values show `-`); the user dropped ID, Owner and Min. Disk/RAM from the
> proposal below. The owner name and ID are in the filter's search string. CSS:
> `td.drawer-toggle`, `.btn-drawer`, `tr.drawer`, `.drawer-kv` (tokens only, so dark mode
> follows). i18n `ShowDetails`, `HideDetails`. Test:
> `drawers_stay_open_across_sorts_and_close_when_filtered_out` (`table.rs`).
> Both clippy variants clean, 240/240 tests. Browser (ttcp-dev, *admin2*, 31 images, 2 API ·
> 0.30 s): click opens/closes, Tab + Enter toggles and keeps focus with the label switching, a
> descending sort keeps the same image's drawer open, filtering it out closes it, dark mode
> reads well, no console errors. *No metadata.* wasn't seen (every image there has properties).
> **Open:** adopting the drawer on other lists (volumes, snapshots) if wanted.

**Goal.** Two changes to Project › Compute › Images, asked for by the user:

1. **Drop the *Owner* column** (`lists.rs`, `ImagesPage`, `col(K::Owner, … owner_cell)`). It
   takes width on every row for something rarely needed. The owner stays available: in the
   drawer below and on the image detail page (*Owner* row).
2. **A small toggle at the start of each row** (a chevron, ▸ / ▾) that opens a **drawer** under
   the row, like Horizon's Angular images table. Horizon's drawer shows a few properties and the
   image's metadata (custom properties) as a key/value list. Check the exact fields on the
   shared Horizon tab (read-only, AGENTS.md §1.4) and keep its labels; the proposal: *ID*,
   *Owner* (project name, else ID), *Min. Disk*, *Min. RAM*, then every custom property
   (`Image.properties`), sorted by key, or *No metadata.* when there is none. Several drawers
   can be open; they close when the list refreshes or the filter changes the rows.

**Implementation.**

- No new API calls: list rows already carry `owner_id` / `owner_name`, `min_disk_gb`,
  `min_ram_mb` and `properties` (`mapping::images`, roadmap 25).
- `components/table.rs`: an optional `DataTable` prop `drawer: Option<fn(&T, Lang) -> AnyView>`.
  When set, a narrow first column holds a `<button aria-expanded>` per row (keyboard-reachable,
  label *Show details* / *Hide details*), and an open row gets a second `<tr class="drawer">`
  with one cell spanning every column. Open rows are kept by row key in a signal, so sorting
  doesn't close them. Other lists can adopt it later (volumes, snapshots).
- `list_page!` gets an optional `drawer = fn` argument, like `busy = …` (roadmap 46), passed to
  `DataTable`. `ImagesPage` passes `image_drawer` (in `lists.rs`): a `Kv` grid of the fields
  above, values with `dash()`, sizes with `bytes`/`GiB`.
- Keep `owner_cell` for the drawer, and add the owner name to the search string (today:
  name, ID, status, visibility), so a user can still filter by owner without the column.
- i18n: `ShowDetails`, `HideDetails` (both languages); the rest reuses existing keys.
- Tests: `table.rs` (pure part: which rows are open after a re-sort, keyed by row key);
  `image_drawer` content for an image with and without properties (SSR render to string, or a
  pure `fn drawer_rows(&Image) -> Vec<(K, String)>` tested instead). Browser check on ttcp-dev:
  open, close, keyboard (Tab + Enter), sort with a drawer open, dark mode.

## 57. Identity dashboard (Projects, Users, Groups, Roles, Application Credentials)

> ✅ **Done (2026-10-26).** All five slices; the notes below say what was built and checked.
> Tested for real on ttcp-dev by the user: *Create Role*, *Create Project*, creating and deleting
> an application credential (with the time zone test). Not yet sent for real: editing or
> deleting projects and roles, users, groups, member and group assignments (all dry-run tested
> and opened in the browser). System-scoped clouds moved to *Also pending*.
>
> **Fixed after closing (2026-10-26):** the user's *MyTest* project, created from *ttcp-spain*,
> didn't show in the list: without `domain_id`, Keystone puts a project created with a
> project-scoped token in its default domain (`Default`), not the user's. Projects, users and
> groups now always carry `domain_id`: `run_action` sets it (`OsAction::needs_domain` /
> `set_domain`, whatever the browser sent) to the session's domain context, else the user's
> domain (`fetch::operation_domain`, a GET of `users/{me}`, so also in dry-run), as Horizon's
> `get_domain_id_for_operation`. Tests: `creations_are_put_in_the_users_domain` and the request
> bodies in `identity_admin_requests_are_horizons`. The *MyTest* project left in `Default` must be
> removed outside Moonlight (it lists only the user's domain).
> *Create Project*, *Create User* and *Create Group* now start with the domain, read-only, as
> Horizon's *Domain Name* / *Domain ID* (`Kind::Info` over `ChoiceSet::OperationDomain`, answered
> by `api::get_choices` with the same `fetch::operation_domain_ref` that `run_action` uses, so
> what is shown is where it goes): *ttcp-spain* and its ID in the browser. Test:
> `identity_create_dialogs_show_where_things_go`.
>
> Earlier progress notes (2026-10-26), kept for reference:
>
> **How Horizon decides, from its source** (`openstack_dashboard/dashboards/identity/*/panel.py`,
> `horizon/base.py`, `openstack_auth/policy.py`, checked on master): each panel's
> `policy_rules` are evaluated against Horizon's bundled default Keystone policy with the scoped
> token's roles, and a panel shows when **any** of its rules passes (an OR, says `base.py`). The
> target is always the signed-in user (`user_id`, the user's `domain_id`); the credentials carry
> no domain or system scope. So with a project-scoped token: Projects (no rule) for everyone,
> with the domain's projects when `identity:list_projects` passes (admin) else the user's own
> (`list_user_projects`) and *Set as Active Project*; Users for everyone (`get_user` passes as
> the owner), listing every user only with `list_users` (admin) else the user alone; Groups and
> Roles for admins; Application Credentials for everyone (owner); Domains only with a
> domain-scoped token; federation off. Confirmed on ttcp-dev's Horizon: in *admin2* (admin) the
> panels are Projects, Users, Groups, Roles, Application Credentials; in *pokemon*
> (member/power_user) Projects (the user's 6), Users (one row, themself), Application
> Credentials, and no Admin dashboard. That Horizon has no *User Credentials* panel (older
> than master).
>
> **Built:** `nav::IDENTITY_NAV` (one group, Horizon's order; Groups and Roles need
> `needs::IDENTITY_ADMIN` = `AnyRole(["admin"])`), `nav::dashboard(path)` picks the menu and
> breadcrumb (*Identity › Projects*), the top bar links *Identity* (active on `/identity`) and
> hides the disabled *Admin* from non-admins. Routes `/identity/{projects,users,groups,roles,
> application_credentials}` (`/identity` redirects to Projects) in `app.rs`; pages in
> `pages/identity.rs` (`identity_page!`). Server fns `list_identity_{projects,users,groups,
> roles}` and `list_app_credentials` (`api.rs`, admin = the scoped token's `admin` role via
> `os::capabilities`) → `fetch::identity_*` (GET only: `users/{me}` for the domain, `domains`
> soft, `projects?domain_id` or `users/{me}/projects`, `users?domain_id`, `groups?domain_id`,
> `roles`, `users/{me}/application_credentials`; an admin list refused with 403 falls back to the
> user's own) → `mapping::identity_*` (`enabled` absent = true, empty description = none,
> nameless → ID, domain names from the domain list plus the session's). *Set as Active Project*
> is a new `MenuItem::action` (`ItemKind::Run`, enabled even with writes off: it only changes
> Moonlight's session) calling `layout::set_active_project`, shared with the header menu. Tests:
> `identity_lists_follow_keystone_quirks` (`mapping.rs`), `identity_admin_panels_need_the_admin_role`
> (`nav.rs`). Both clippy variants clean, 252/252 tests.
>
> **User detail** (`/identity/users/:id`, the Users name links to it; `get_identity_user` →
> `fetch::identity_user` → `mapping::identity_user_detail`): Horizon's overview, field for field
> (Name, ID, Domain Name, Domain ID, Description, Email, Enabled, Password Expires At, Lock
> password from `options.lock_password`, Primary Project named when known, other attributes as
> extra rows). The deployed Horizon shows no tabs there for a member; master also has Role
> assignments, Groups and Credentials tabs (left for slice 2). `DetailHeader`'s breadcrumb now
> follows the dashboard (*Identity › Users › admin2*).
>
> **Application credentials (slice 3):** *Create Application Credential* (`ops::
> create_app_credential_dialog`, Horizon's fields: name, description, secret (empty = generated),
> expiration date and time (`model::app_credential_expiry`: a date alone is midnight, a time alone
> today, UTC) with themed pickers (`components/datetime.rs`, `Kind::Date` / `Kind::Time`: a month
> calendar with past days disabled, and hour/minute columns; typing still works; chosen over the
> browser's inputs by the user), roles from the new `ChoiceSet::TokenRoles` (the token's roles as
> Keystone spells them; none = all), access rules (a JSON or YAML list, Horizon's help and examples
> under the field via `Field::help_code`; parsed on the server by `actions::parse_access_rules` with
> `yaml-rust2` and checked against Keystone's schema in `AccessRule::check`), *Unrestricted
> (dangerous)* with a red label (`Field::danger`); the Kubernetes namespace not offered), bulk and
> row delete. `OsAction::AppCredentialCreate` / `AppCredentialDelete`; `run_action` sets `user_id`
> from the session (`OsAction::set_user`, also inside a batch), so users manage only their own. The
> secret comes back once in `ActionOutcome.secret` (`SecretKind::AppCredential`, `Secret.fields`
> shown with copy buttons, `Secret.extra` downloads); `secret` is masked in request previews
> (`SECRET_KEYS`) and never in `Debug`.
>
> **Download templates** (asked for by the user): `openrc` and `clouds.yaml`, for API Access and
> for a new application credential, are rendered on the server (`server/downloads.rs`,
> `minijinja`) from built-in templates in `server/templates/`, replaceable with `[api_access]
> openrc_template`, `clouds_yaml_template`, `app_credential_openrc_template`,
> `app_credential_clouds_yaml_template` (Horizon's `OPENRC_CUSTOM_TEMPLATE` /
> `OPENSTACK_CLOUDS_YAML_CUSTOM_TEMPLATE`). Horizon's variable names, its `shellfilter` and
> `{% load %}` are accepted, so its templates work unchanged; each template is compiled and
> rendered once at start-up (an error stops it). `Credentials` now carries the rendered files.
> Documented in `CONFIGURATION.md` and `moonlight.conf.example`. Also fixed: password inputs had
> no field styling (the *Secret* field here, *Launch*'s admin password, *Rescue*).
>
> Tests added: `user_detail_reads_options_primary_project_and_extras`,
> `application_credentials_are_created_with_the_secret_masked_and_deleted`, `expiry_follows_
> horizon`, `identity_actions_are_pointed_at_the_signed_in_user`, the `downloads` tests (the old
> `openrc`/`clouds.yaml` expectations, application credential files, a Horizon template
> unchanged, a broken template and a missing file refused), and the secret `Debug` test now
> covers `fields`/`extra`, `access_rules_are_read_as_json_or_yaml_like_horizon`, and the picker
> logic (`datetime.rs`: month grid, month stepping, hour/minute). Both clippy variants clean,
> 266/266 tests (now also `project_members_join_direct_and_group_roles`,
> `roles_are_created_renamed_and_deleted`, `utc_values_say_so`).
>
> **Time zone test (2026-10-26, a real create, authorized by the user).** Browser in
> Europe/Madrid (UTC+1). `moonlight-tz-test` (role `member`, description "safe to delete") was
> created with expiry 2026-10-27 03:15: sent `"expires_at": "2026-10-27T03:15:00"` (no zone:
> Keystone reads UTC), listed by Keystone/Horizon as `2026-10-27T03:15:00.000000`, by Moonlight
> as `2026-10-27 03:15` — consistent, all UTC. The secret box showed name, ID and secret with
> the three downloads (Horizon's templates; the secret never in the request preview). Fixes from
> the test: the Expiration column (and *Password Expires At*) now says `UTC` (`widgets::utc_time`)
> so a reader in another zone doesn't take 03:15 for local time; `app_credential_expiry` takes
> the current UTC time and refuses an expiry not later than now (Horizon sends those: a date
> alone is 00:00 UTC, so *today* alone was already past; a time alone that already passed);
> after a failed action the dialog shows *Back* (to the form, values kept) and *Close* instead
> of only × (every dialog). A *Now* button left of the clock fills the current UTC time (asked
> for by the user). The first click on *Create* once did nothing; not reproduced since. The
> user then deleted the test credential from the list (delete tested for real, OK).
>
> **Project detail** (asked for by the user): the name links to `/identity/projects/:id` when
> Horizon's `identity:get_project` would pass (admins, or the project signed in to);
> `get_identity_project` → `fetch::identity_project` → Overview (Name, ID, Domain Name, Domain ID,
> Enabled, Description) and, for admins, Users (direct roles, and *Roles from Groups* as
> `role (group)`: `role_assignments?scope.project.id&include_names` plus each group's users in
> parallel, `mapping::project_members`) and Groups tabs. **Roles writes** (asked for by the user,
> part of slice 4): *Create Role*, per row *Edit* (the name) and *Delete Role* (warns that its
> assignments go too), bulk *Delete Roles*; `OsAction::RoleCreate` / `RoleUpdate` / `RoleDelete`
> (`identity::v3::role::{create, set, delete}`), dry-run tested. *Create Role* tested for real by
> the user on ttcp-dev (OK); *Edit* and *Delete Role* only opened, not submitted.
> Identity writes follow the general `[writes] mode`, like every other write (decided below).
>
> **Browser (ttcp-dev, writes on, nothing submitted).** As a member (admin2 with only
> `power_user`): panels Projects, Users, Application Credentials, no *Admin*; Users lists only
> admin2 and its name opens the overview (5 API · 0.11 s) with the same values as Horizon's;
> API Access's downloads render from the templates. As an admin: Projects 123 (4 API · 0.23 s,
> *Set as Active Project* only on the user's other project), Users 144 (3 API · 0.20 s), Groups
> 316 (3 API · 0.22 s), Roles 7 (1 API · 0.05 s), *Admin* shown. Create dialog: the roles are
> the token's (`admin`, `member`, `reader`), the calendar flips up near the bottom with past days
> disabled and sets `2026-10-29`, the time picker sets `03:15` and closes, Access Rules' help
> and examples show, *Unrestricted* is red. **Not seen:** a real create and its secret box
> (writes are on). A server panic ("`sandboxed-arenas` is
> active, but no Arena is active") was logged right after two restarts during the hung builds
> and not since (6 restarts).
>
> **Items 1–3 of what was left (2026-10-26, built, tested and checked in the browser):**
>
> - **Reads.** A user's *Role assignments* (scope with project link, role, inherited:
>   `role_assignments?user.id&include_names`, `mapping::role_assignment_rows`) and *Groups* tabs for
>   admins; a group page (`/identity/groups/:id`: overview and members, the list's name links to
>   it); an *Implied Roles* column (`role_inferences`); the application credential page
>   (`/identity/application_credentials/:id`: overview and access rules); on the current project's
>   page, *Quotas* links to the Overview.
> - **Admin writes** (`OsAction`s with dry-run tests asserting each request): projects
>   (`ProjectCreate` in the user's domain, see the fix in the ✅ note, `ProjectUpdate` with enabled,
>   `ProjectDelete`, bulk delete; the current project can't be ticked), *Manage Members* / *Modify
>   Groups* on the project page (`components/assignment_rows.rs`, `Kind::Assignments`: members with
>   a checkbox per role, an *Available* list; `model::assignment_changes` sends only the grants and
>   revokes that changed, `ProjectRoleGrant` / `ProjectRoleRevoke`, as a batch), users (`UserCreate`
>   as JSON for Keystone's `email`, with password twice, primary project and a role granted on it
>   after the create, enabled, lock password; `UserUpdate`, `UserSetPassword` (masked),
>   `UserSetEnabled`, `UserDelete`, bulk delete), groups (`GroupCreate` / `Update` / `Delete`, bulk
>   delete, *Manage Members* as a Pick over users sending `GroupAddUser` / `GroupRemoveUser`).
>   Choice sets `IdentityRoles`, `IdentityUsers`, `IdentityGroups`, `IdentityProjects`.
> - **Safety rules** in `run_action` (`OsAction::identity_safety`, also inside batches): no deleting
>   or disabling one's own user or the current project, no removing one's own roles on it (stricter
>   than Horizon's `admin`-only rule: telling roles apart needs a lookup dry-run can't make).
> - **Domains** (`[keystone] multidomain`, Horizon's `OPENSTACK_KEYSTONE_MULTIDOMAIN_SUPPORT`;
>   `Requires::MultiDomain` doesn't fail open; `needs::DOMAINS` adds the admin role): the Domains
>   panel first in the menu, *Set Domain Context* per row and *Clear Domain Context*
>   (`set_domain_context`, stored in the session cookie as `domain_context`), which scopes the
>   Projects, Users and Groups lists (`fetch::list_domain`). Off on ttcp-dev (its admins can't list
>   domains anyway), so unverified there.
>
> Tests added: `role_assignments_name_their_scope`, `domains_mark_the_context`,
> `identity_admin_requests_are_horizons`, `nobody_locks_themselves_out`,
> `member_changes_are_only_what_changed`, `domains_need_the_setting_even_when_detection_failed`,
> implied roles in the identity list test. Both clippy variants clean, 272/272 tests.
>
> **Browser (ttcp-dev, admin2 in *admin2*, roles admin/member/reader; nothing submitted):**
> Users 144 with *Create User* and *Delete Users*; a user's menu (Edit, Change Password, Disable
> User, Delete User) and tabs (`joseluistestmember`: no direct assignments, group
> GR_TEF_Operators, 7 API · 0.22 s); the group page (4 API · 0.14 s) and its *Manage Members*
> (1 allocated, 143 available); Roles' implied column (admin → member, member → reader); Projects
> with *Create Project*, the current one not selectable, *Quotas* → Overview, *Manage Members*
> (admin and admin2 with `admin`) and *Modify Groups*; *Create User* refuses different passwords
> before sending and shows *Role* only with a primary project; Domains hidden (`multidomain`
> off); no console errors. Fixed from the check: the member pickers listed every domain's users
> (157, service users included): `ChoiceSet::Identity{Users,Groups,Projects}` now take the
> current project's domain (`fetch::project_domain`), 143 users as Horizon; the *Available*
> list now uses the Allocated/Available picker's layout, as a group's *Manage Members* (asked for by
> the user): *Allocated* with a checkbox per role and ↓, *Available* with its filter and ↑, each in
> the picker's scroll area (260 px) inside the dialog; every available row is listed (the
> 200-row cap is gone). Checked and approved by the user in the browser.
>
> **Decided (2026-10-26, by the user):** no separate `[identity] writes` switch; identity
> changes go through `Exec` and the general `[writes] mode` (`off` / `dry-run` / `on`) like every
> other write.
>
> **Left after closing the item:** see the ✅ note at the top (untested real writes) and *Also
> pending* (system-scoped clouds).

**Goal.** The top bar shows *Identity* greyed out (*Coming soon*, `components/layout.rs`).
Make it a dashboard like Horizon's Identity, with its panels and what each user may see:

- **Projects**: name, description, project ID, domain, enabled. Admins see every project of the
  domain; other users see their own (Horizon does the same). Detail: members (users and groups
  with their roles) and quotas link to the Overview when it's the current project.
- **Users** (admin): name, email, user ID, domain, enabled, password expiry. Detail: projects
  and roles (role assignments), groups.
- **Groups** (admin): name, description, members.
- **Roles** (admin): name, ID, implied roles.
- **Application Credentials** (every user, their own): name, project, description,
  expiration, roles, unrestricted. Create returns a **secret shown once**, like a generated key
  pair (item 7), plus Horizon's downloads (`openrc` and `clouds.yaml` for that credential).
- **Domains** (admin, multi-domain clouds only): list and *Set Domain Context* as Horizon.
- Not planned: identity providers, mappings and protocols (federation), which Horizon shows
  only when WebSSO is configured (dropped from item 80 by the user).

Keep Horizon's panel order, columns, breadcrumbs (*Identity › Projects*) and action names.

**Implementation**, in slices (read-only first; each slice dry-run tested):

1. **Navigation.** `components/nav.rs` models one dashboard (Project); add a second, *Identity*,
   with its own route prefix `/identity/...` in `app.rs` and its panels' `requires`. The top
   bar's *Identity* becomes a link, active on `/identity`. Gating: Keystone's policy can't be
   read through the API, so admin panels use `Requires::AnyRole(&["admin"])` (the scoped
   token's roles, `os::token_roles`) and still handle a 403 with the friendly forbidden page
   (item 14), never a broken page. *Projects* and *Application Credentials* show for everyone.
2. **Reads.** `fetch.rs` (GET only) with the SDK's `identity::v3` modules: `project::list`
   (admins; filtered by `domain_id`) or `user::project::list` for the user's own (try the
   admin list, fall back on 403), `user::list`, `group::list` + `group::user::list`,
   `role::list` + `role_inference`, `role_assignment::list` with `include_names`, and
   `user::application_credential::list`. Models and pure mappers in `model.rs` /
   `mapping.rs` with Keystone-shaped JSON tests (missing email, `password_expires_at: null`,
   `enabled` absent = true). Server fns `list_identity_*` / `get_identity_*` in `api.rs`.
   Pages in a new `pages/identity.rs` with `list_page!` and `DetailHeader`.
3. **Application credentials (writes any user can do).** `OsAction::{AppCredentialCreate,
   AppCredentialDelete}`: `user::application_credential::create` (name, description,
   expires_at, roles subset, unrestricted, access rules left out) returns `secret` once →
   `ActionOutcome.secret`, never logged, previews mask `secret` (add it to `SECRET_KEYS`).
   Downloads built from the session like *API Access* (item 24), with
   `auth_type: v3applicationcredential`.
4. **Admin writes.** Projects (create, edit, enable/disable, delete), users (create with a
   password typed by the admin, edit, change password, enable/disable, delete), groups
   (create, edit, add/remove users), role assignments (*Manage Members* on a project:
   user/group × role, a diff like *Edit Security Groups*). Horizon's safety rules, enforced in
   `apply` and not only in the dialogs: an admin can't delete or disable their own user or the
   project they are signed in to, and can't remove their own `admin` role on it. Every delete
   is a destructive dialog that lists the affected resources.
5. **Domains** when `[keystone]` multi-domain is in use (`domain::list`), *Set Domain Context*
   stored in the session cookie, scoping the identity lists.

**Open questions.**

- Clouds that enforce Keystone **system scope** (`[oslo_policy] enforce_scope = true`) refuse
  user/role admin calls with a project-scoped token, even for admins. Check how the test cloud
  is configured; supporting it means a second, system-scoped connection in `os.rs`.
- ~~**Identity writes on a shared cloud**: an extra `[identity] writes` switch?~~ Decided
  (2026-10-26): no; identity writes follow the general `[writes] mode` like every other write.
- Verify every slice in the browser on the test cloud; production stays dry-run.

**Settings that come with it** (moved from item 29): the Keystone admin settings
(`OPENSTACK_KEYSTONE_ADMIN_ROLES`, default role, domain admin, `ENFORCE_PASSWORD_CHECK`…).

## 58. Key Manager: *Orders* (Barbican generates a key or an RSA key pair)

> 🔗 **Issue:** [#3]
>
> ✅ **Done** (2026-11-14). *Key Manager › Orders* (`/project/key_manager/orders`, `nav.rs`), same
> plugin and gating as item 55. **Reads** (GET only): `fetch::orders` (`km_all(os, "orders")`) and
> `fetch::order` (`GET v1/orders/{id}`), server functions `list_orders` / `get_order`,
> `mapping::orders` → `model::OrderRow` (ID from `order_ref`; `meta` name, algorithm, bit length,
> mode, expiration; `error_status_code` as a number or a string; the generated `secret_ref` /
> `container_ref` as IDs; newest first). List (`lists.rs::OrdersPage`: Name, Order Type,
> Algorithm, Status with the busy bar, *Generated* linked to the secret or container, Expiration,
> Created) and page (`key_manager.rs::OrderDetailPage`: the error box when `ERROR`, a note while
> `PENDING`), both polled while `OrderRow::busy`. **Writes:** `OsAction::OrderCreate(OrderSpec)` →
> `POST v1/orders` `{"type", "meta": {name, algorithm, bit_length, mode, payload_content_type:
> application/octet-stream, expiration, passphrase}}` and `OsAction::OrderDelete` → `DELETE
> v1/orders/{id}`; `OrderSpec::check` (dialog and `actions::keymgr::order_body`): `key` = AES
> 128/192/256 with a mode, `asymmetric` = RSA 2048/3072/4096 with an optional passphrase,
> `certificate` refused. The passphrase is a `Hidden` (no `Debug`), and `passphrase` joined
> `SECRET_KEYS` so previews show `********`; `created_id` reads `order_ref`. *Order Key* dialog
> (`ops::order_key_dialog`): type, name, bit length and mode (keys) or bit length and passphrase
> (key pairs), expiration date and time on one row; the button is on Orders only (the open
> question: an order is not a secret, and Barbican names what it generates after it). *Delete
> Order* (row, page, bulk) says the generated secret or container stays. i18n both languages
> (`pending` status, the two order types in `key_manager_term`). Docs: `CONFIGURATION.md` and
> `moonlight.conf.example` list Orders under `key-manager`. Tests: `orders_map_pending_active_and_failed`,
> `orders_take_aes_keys_and_rsa_pairs_of_known_sizes`, `pending_orders_are_busy`,
> `orders_send_barbicans_body_and_mask_the_passphrase` (dry-run: both bodies, the masked
> passphrase, a refused size, the `DELETE`), `order_key_builds_a_key_or_a_key_pair`,
> `deleting_an_order_says_the_key_stays`; both clippy runs clean, 605 tests pass. **Browser**
> (ttcp-dev, *pokemon*, dark, English): the panel lists 0 orders in 1 API call, 0.20 s; *Order
> Key* opens with *Symmetric Key*, 256 and `cbc`, and *RSA Key Pair* swaps in 2048–4096 and the
> passphrase; nothing submitted; no console errors. **A real order** (2026-11-14, placed by the
> user: *test1*, RSA Key Pair, 4096 bits, expiring in a day, no passphrase): listed *Active* with
> rsa / 4096 and *Generated* linked to its container; its page (1 API call, 0.03 s) shows every
> field; the container is `rsa`, *Active*, with its *Private Key* and *Public Key* (no passphrase
> given, so no third role); no console errors. **Not verified:** a symmetric key order, the
> `PENDING` polling (the order was already active), an asymmetric order with a passphrase; Spanish.

**Goal.** Let users ask Barbican to generate secret material instead of uploading it: an
*Order Key* dialog for a symmetric key (`type: key`, stored as a secret) or an RSA key pair
(`type: asymmetric`, stored as an `rsa` container with `public_key`, `private_key` and an
optional `private_key_passphrase`), and a read-only *Orders* panel. Low value, hence P3: Octavia's
TLS listeners need CA-signed certificates, which users upload (*Store Secret*, *Create
Container*, item 55); Cinder's encryption keys are created by Cinder itself. Neither Horizon
nor barbican-ui offers orders. **Certificate orders** (`type: certificate`, CA plugins) are
deprecated and rarely deployed: not offered.

**Implementation.**

- Same plugin and gating as item 55 (`Plugin::KeyManager`, `needs::KEY_MANAGER`); a third
  panel *Orders* in the *Key Manager* group (`/project/key_manager/orders`).
- Reads (`fetch.rs`, GET only): `GET v1/orders` through `km_all` (same `limit`/`offset`/`total`
  pages), `GET v1/orders/{id}`. Model `OrderRow`: ID from `order_ref` (`mapping::ref_id`),
  `type`, `status` (`PENDING`, `ACTIVE`, `ERROR`), `meta` (name, algorithm, bit length, mode,
  expiration), `error_status_code` / `error_reason`, `created`, and the result's
  `secret_ref` or `container_ref`, linked to its detail page. Mapper test with Barbican-shaped
  JSON (pending, active with a ref, error with a reason).
- Orders run asynchronously: poll the list while any order is `PENDING` (`list_page!`'s
  `busy`, roadmap 46).
- Writes: `OsAction::OrderCreate(OrderSpec)` → `POST v1/orders`
  `{"type": "key"|"asymmetric", "meta": {name, algorithm, bit_length, mode, expiration,
  payload_content_type}}`, `create` returning the ID from `order_ref`; `OsAction::OrderDelete`
  → `DELETE v1/orders/{id}` (deletes the order record only; the generated secret or container
  stays, say so in the dialog). Dry-run tests asserting both bodies and paths; server-side
  checks of type, algorithm (`aes` for keys, `rsa` for key pairs) and bit length
  (128/192/256 for AES; 2048/3072/4096 for RSA).
- *Order Key* dialog in `ops.rs`: type, name, algorithm (follows the type), bit length, mode
  (`cbc` for keys), expiration (reuse `app_credential_expiry`); also a *Create* button on the
  Secrets and Containers lists, or only on Orders (**open question**).
- i18n for every label and order status, both languages. Verify on ttcp-dev (it has Barbican);
  check that an asymmetric order's container shows its three roles on its page.

## 59. Key Manager: the project's preferred secret store (multiple-store Barbican)

> 🔗 **Issue:** [#4]

**Goal.** On a Barbican deployed with several secret stores (`[secretstore]
enable_multiple_secret_stores = True`; e.g. an HSM through PKCS#11 next to the software
`simple_crypto` store, or KMIP and Vault), show which stores exist and which one the current
project uses, and let a project admin pick the project's **preferred** store. New secrets of the
project then go to that store; existing secrets stay where they are (Barbican does not migrate
them; say so in the dialog). Without a preferred store the project uses the global default.
Neither Horizon nor barbican-ui offers this. Single-store deployments (the usual case, and
ttcp-dev unless it says otherwise) answer 404 on these endpoints: then nothing is shown.

What the user sees: a *Secret Stores* card or tab under *Key Manager* (**open question**, to settle
when implemented; the user's current lean: on the *Secrets* list page, not a third panel) listing
each store: name, secret store plugin, crypto plugin, status, *Global default* and *Preferred for
this project* badges. Actions: *Set as Preferred* on a store and *Unset Preferred* on the current
one, both `Dialog::simple` (non-destructive, but the confirmation text says which secrets are
affected).

**Implementation.**

- Barbican v1 *Secret Stores* API, through `JsonRequest::key_manager` like item 55:
  `GET v1/secret-stores` (`secret_stores`, each with `secret_store_ref`, `name`,
  `secret_store_plugin`, `crypto_plugin`, `global_default`, `status`, `created`, `updated`),
  `GET v1/secret-stores/global-default`, `GET v1/secret-stores/preferred` (404 when the
  project has none, which is not an error). Reads in `fetch.rs`, `soft()` on the preferred one.
  Detection: a 404 on the list means multiple stores are off; map it to an empty result plus a
  flag rather than an error page (a `Timed<SecretStores { enabled, stores, preferred_id }>`).
- Model `SecretStoreRow`; pure mapper (ID from `secret_store_ref` via `mapping::ref_id`) tested
  with Barbican-shaped JSON (two stores, one global default, a preferred one, `crypto_plugin:
  null` for KMIP).
- Writes: `OsAction::SecretStoreSetPreferred { id }` → `POST v1/secret-stores/{id}/preferred`
  (no body) and `OsAction::SecretStoreUnsetPreferred { id }` → `DELETE
  v1/secret-stores/{id}/preferred`; in `OsAction::plugins` as `KeyManager`; dry-run tests
  asserting method and path.
- Policy: Barbican lets only the project's admins set the preferred store (`secretstore_preferred:
  post`/`delete`, `rule:admin`), and listing stores may be admin-only too depending on the
  release. Gate the actions with `needs::IDENTITY_ADMIN`-style role checks (`Requires::AnyRole(&
  ["admin"])`) and show the read-only card to everyone who can read it; a 403 on the list hides
  the card like a 404.
- i18n for every label and badge, both languages. Verify on a cloud with multiple stores; on
  ttcp-dev first check whether `GET v1/secret-stores` answers (likely 404), and only open the
  dialogs.

## 60. 🐞 FIX: *Usage Summary* shows `-0.00` for zero consumption

> ✅ **Done.** `model::fixed(v, places)` formats without a negative zero (`-0.00` → `0.00`, a real
> `-1.50` stays); `i18n::decimal` and `UsageSummary::csv` (totals and per-instance hours) use it.
> Cause confirmed: an empty `f64` `.sum()` is `-0.0` (`an_empty_period_totals_zero_not_minus_zero`
> asserts it). Tests: `decimal` with `-0.0` in both languages, `-0.001`, `-1.5`, 0 places; the
> empty-period CSV. Verified on the Overview for January 2020 (no usage): the three totals read
> `0.00` and the CSV link has no `-0.00`.

**Goal.** Project › Overview › *Usage Summary* shows *VCPU-Hours*, *GB-Hours* and *RAM-Hours*
as `-0.00` when the period has no consumption; it must read `0.00` (`0,00` in Spanish), as
Horizon shows. The downloaded CSV has the same `-0.00` in its three totals.

**Cause (confirmed with a test program on rustc 1.98).** `UsageSummary::{vcpu_hours,
gb_hours, ram_mb_hours}` (`model.rs`) `.sum()` an `f64` iterator, and summing an **empty**
`f64` iterator yields `-0.0` (the IEEE additive identity Rust's `Sum` starts from), which
`format!("{:.2}")` prints as `-0.00`. A product with a negative zero, or a tiny negative
rounding to zero (`-0.001` → `-0.00`), prints the same way.

**Implementation.**

- Normalise at the formatter so every number in the UI benefits: in `i18n::decimal` (used by
  the Overview totals), add `0.0` to the value (`-0.0 + 0.0 == +0.0`) and treat a result that
  rounds to zero at `places` as `0`; same in `UsageSummary::csv` for the totals and the per-row
  hours (a small `fn fixed(v: f64, places: usize) -> String` in `model.rs` shared by both, or
  `decimal` calling it).
- Tests next to the code: `decimal(EnUs, -0.0, 2) == "0.00"`, `decimal(EsEs, -0.0, 2) ==
  "0,00"`, `decimal(EnUs, -0.001, 2) == "0.00"`, a real negative stays negative (`-1.5` →
  `-1.50`); `UsageSummary` with no servers: totals `0.0` formatted `0.00` and a CSV without
  `-0.00`. Name the cause in the test message (empty `f64` sum is `-0.0`).
- Check the other `decimal(` call sites (`grep -rn "decimal(" src`, six today) still read
  right, and verify on the Overview with a period that has no usage (dry-run is irrelevant:
  GET only).

## 61. Security group *Add Rule*: help text under every field

> ✅ **Done.** `ops::add_rule_dialog` puts a help text under each of its eight fields (keys
> `DirectionHelp` … `RuleDescriptionHelp`, English and Spanish, in `i18n.rs`), including the ICMP
> type and code for the port fields; the label is now *To Port* (the "empty = same" hint is in
> its help). Ports stay visible whatever the protocol. Test
> `every_rule_field_has_help_and_the_to_port_label_has_no_hint`. Checked on ttcp-dev: each
> help text shows under its field.

**Goal.** The *Add Rule* dialog (Network › Security Groups › a group › *Add Rule*) shows bare
fields; users don't know what *Ether Type*, *Remote CIDR* or *Remote Security Group* mean or
how they combine. Horizon explains them in a side panel ("Rules define which traffic is allowed
to instances…"). Put a short help text **under each field** (`Field::help`, as in *Store
Secret*, item 55), and move the hint now in a label, *To Port (empty = same)*, into the help
text: the label becomes *To Port*.

Help texts (English and Spanish; wording to refine when implementing):

- *Direction*: ingress = traffic arriving at the instances, egress = leaving them.
- *Ether Type*: IPv4 or IPv6; must match the remote CIDR's family.
- *IP Protocol*: empty = any protocol (then no ports); TCP, UDP or ICMP.
- *From Port* / *To Port*: a single port or a range, 1-65535; *To Port* empty = the same as
  *From Port*; both empty = every port. **For ICMP** they are the ICMP *type* and *code* (Neutron
  reuses `port_range_min`/`port_range_max`), e.g. type 8 = echo request (ping).
- *Remote CIDR*: the addresses the rule allows (`0.0.0.0/0` = anywhere in IPv4, `::/0` in IPv6).
- *Remote Security Group*: instead of a CIDR, allow traffic from instances in that group; when
  set, the CIDR is ignored (`ops::add_rule_dialog` already sends only the group).
- *Description*: optional, shown in the rules table.

**Implementation.**

- `components/ops.rs::add_rule_dialog`: `.help(tr(K::…Help))` on each `Field`; fix its doc
  comment, which mentions "Horizon's rule templates" that the dialog doesn't have.
- `i18n.rs`: `PortTo => "To Port", "Puerto final"` (it is used only here), plus one
  `…Help` key per field in both languages.
- The port fields stay visible whatever the protocol (the user's decision, for now): no
  `when` on them, only the help text saying they are ignored without a protocol.
- Verify by opening the dialog in the browser without submitting.

## 62. Orchestration (Heat): Stacks, Resource Types, Template Versions

> ✅ **Done (2026-10-28).** All four slices, checked on ttcp-dev; the Template Generator stays
> out (see the goal).
>
> *Stacks* (`pages/stacks.rs`): list and detail with Horizon's tabs (*Topology*, *Overview*,
> *Resources*, *Events*, *Template*), polling while `*_IN_PROGRESS`. Reads in `fetch.rs` through
> `JsonRequest::orchestration` (relative paths after Heat's `…/v1/<project_id>`); `stack` finds
> the name with the list's `id` filter, as Heat paths need `stacks/{name}/{id}`. Pure mappers
> in `mapping.rs`, tested with Heat-shaped JSON. Event statuses get no busy bar (an event is a
> past transition). The busy bar sits beside status pills (`.pill + .busy`, all pages).
>
> *Topology* is a graph: the stack in the middle, each resource with its icon from draw.io's
> OpenStack library (`mxgraph.openstack`, Apache 2.0; 18 stencils converted to SVG paths in the
> generated `components/heat_icons.rs`), coloured by status (in progress pulses), arrows to what
> it depends on, dashed links from the stack to the resources nothing requires (as Horizon).
> Other types show their initials (`LB`, `QSS`, `STK`). Pure parts in `components/stack_graph.rs`;
> layout `topo_layout::force_edges` (the network graph's, generalised); pan/zoom `Canvas` moved
> to `components/topo_canvas.rs`, shared with *Network Topology*. *List* shows the dependency
> table.
>
> The tab's toolbar has a legend (`graph_legend`): solid arrow *Depends on*, dashed *Part of the
> stack*, and the four status colours; icons are not listed (requested by the user).
>
> *Resource Types* and *Template Versions* (`pages/heat_catalog.rs`): lists (131 types and 13
> versions on ttcp-dev, 1 call each, like the production Horizon) and details: a type's
> properties and attributes as tables plus the raw schema, a version's functions.
>
> Actions (`OsAction::StackCheck/StackSuspend/StackResume/StackDelete`, `POST …/actions` and
> `DELETE stacks/{name}/{id}`): row and header menus (`ops::stack_items`; only *Delete* while
> Heat is busy, *Resume* only when suspended), bulk on the list (`ops::bulk_stack_items`; the
> selection key is `model::stack_key`, `name/id`). Delete warns that the stack's resources go
> too. The stack name is a path segment, so `check_ids` checks `name` for these variants.
>
> *Launch Stack* and *Change Stack Template* are a page (`pages/stack_launch.rs`,
> `/project/stacks/launch` and `/project/stacks/{id}/change`), because the parameter fields come
> from the template: step one takes the template (text, *Load from a file* or URL) and an
> optional environment; *Next* calls `run_stack_validate` (Heat's `POST validate`); step two
> takes name, timeout, rollback and the parameters (lists for `allowed_values`, password for
> hidden ones); *Preview Stack* calls `run_stack_preview` (`POST stacks/preview`). Both are
> read-only POSTs through `Exec` in `server/heat.rs` (AGENTS.md §1.3); in dry-run the
> parameters are read from the template text (`heat::local_info`). *Launch* opens the usual
> dialog running `OsAction::StackCreate` (`POST stacks`); *Change* runs `StackUpdate` as
> `PATCH stacks/{name}/{id}`, so blank parameters (hidden ones Heat masks) and the environment
> keep their values. Hidden values are masked in request previews (`Exec::hide_params`); bodies
> over Heat's 512 KiB are refused. Server fns taking a `StackSpec` use `input = Json`: the form
> encoding drops empty lists (found in the browser: `missing field hidden`).
>
> Checked on ttcp-dev, project pokemon (the user allowed it): validate, preview (8 resources)
> and launch of `moonlight-test-62` (router on `public-dummy-alh1`, tenant network, CirrOS
> 0.6.3 booted from a volume in `alh1`, floating IP; template in the session scratchpad):
> *Create Complete* in ~35 s with outputs, graph of 9 nodes. *Change Stack Template* loads
> prefilled. The user deleted the stack from Moonlight: removal worked. Relaunched, then run
> for real from the stack page: *Check* → *Check Complete*, *Suspend* → *Suspend Complete* (the
> menu then offered *Resume*), *Resume* → *Resume Complete*, and *Change Stack Template* (an
> output added, `flavor` left blank, timeout 45) → `PATCH`, *Update Complete*, the new output
> shown, `flavor` kept at `A0.1-0`, timeout 45 min.
>
> The debug server then crashed with `tokio-rt-worker has overflowed its stack` on the first
> request after a start (stack page open, live reload). Tokio's workers had 2 MiB; `main.rs` now
> builds the runtime with 16 MiB (`WORKER_STACK`). Verified: at 1 MiB the same restart crashes
> at once, at 16 MiB three restarts with the stack page open stayed up.
>
> Left (not planned): resources inside nested stacks (`nested_depth`) in the graph; `get_file`
> includes (Heat's `files` map) in launched templates; a preview for updates (`PUT …/preview`).

Split out of item 5, like 54 and 55. The production Horizon has this group, so it is parity
users will miss (P2).

**Goal.** Horizon's *Orchestration* group with its panels, for clouds that run Heat
(`orchestration` in the catalog). Today the group exists in `components/nav.rs` with no panels
(shown disabled where Heat is, behind the `orchestration` plugin). Seen on the production
Horizon (item 5's review): **Stacks** (*Launch Stack*, *Preview Stack*, *Check*, *Suspend*,
*Resume*, *Change Stack Template*, *Delete*; bulk *Check*/*Suspend*/*Resume*/*Delete*),
**Resource Types** (131 there), **Template Versions** (13) and the drag-and-drop **Template
Generator** (left out of this item, now item 92: largest, least used).

What the user gets:

- *Stacks* list: Name (linked), Created, Updated, Status (`CREATE_COMPLETE`, `*_IN_PROGRESS`
  with the busy bar and polling, `*_FAILED` red), actions per row.
- Stack detail with Horizon's tabs: *Topology* (resources as a graph; **open question**:
  reuse `topo_layout.rs` or a simple dependency list first), *Overview* (ID, description,
  status and reason, outputs, parameters, timeout, rollback, created/updated), *Resources*
  (name linked to the resource's own page when Moonlight has one: server, volume, network,
  port, router, floating IP, security group, load balancer, secret; type, status, reason),
  *Events* (newest first), *Template* (read-only text).
- *Resource Types* list (search; detail with the type's schema: properties and attributes)
  and *Template Versions* list (detail: the functions each version supports).
- *Launch Stack*: template from a file (`Field::area` with *Load from a file*), a URL or typed
  text; optional environment; then the template's parameters as fields (Horizon builds that
  form from Heat's validation); name, timeout, rollback on failure. *Preview Stack* shows
  what would be created.
- Row and header actions: *Check*, *Suspend*, *Resume*, *Change Stack Template* (same form as
  launch, prefilled), *Delete Stack* (destructive dialog listing the stacks; deleting a stack
  deletes every resource it created: say so).

**Implementation.**

- Gating exists: `model::Plugin::Orchestration`; the group's `requires` already needs the
  plugin and `Service("orchestration")`. Add the panels to the empty `panels: &[]`
  (`/project/stacks`, `/project/resource_types`, `/project/template_versions`), drop the
  "shown disabled" special case in `Group::visible` if nothing else uses it, call
  `plugin_enabled(Plugin::Orchestration)?` in every server function, list the actions in
  `OsAction::plugins`.
- No Heat API in the SDK: `JsonRequest` with `ServiceType::Other("orchestration")`, a
  `JsonRequest::orchestration` constructor like `key_manager` (item 55). Heat's catalog URL
  usually ends in `/v1/<project_id>` (the SDK keeps project-scoped endpoints as they are), so
  paths are relative: `stacks`, `resource_types`. **Check** on the cloud whether discovery is
  needed (likely not).
- Reads (`fetch.rs`, GET only): `GET stacks` (paged with `limit`/`marker`; `links` gives the
  next page), `GET stacks/{name}/{id}`, `…/resources?nested_depth=…`, `…/events?sort_dir=desc`,
  `…/template`, `GET resource_types`, `GET resource_types/{type}`, `GET template_versions`,
  `GET template_versions/{v}/functions`. Models `StackRow`, `StackDetail`, `StackResource`,
  `StackEvent`; pure mappers tested with Heat-shaped JSON (status split into action and state,
  `parameters` with Heat's own `OS::*` keys hidden, outputs with `output_error`).
- **Read-only POSTs:** Heat's *Preview* (`POST stacks/preview`) and template validation
  (`POST validate`, which also returns the parameter list for the launch form) change nothing,
  but AGENTS.md §1.3 allows read-only POSTs only after asking. **Open question for the user:**
  allow them (through `Exec`, like the console calls) or build the parameter form by parsing
  the template's `parameters` section in Moonlight (YAML, `yaml-rust2` is already a
  dependency) and skip *Preview*.
- Writes (`actions.rs`, dry-run tests asserting each body): `OsAction::StackCreate(StackSpec)`
  → `POST stacks` (`stack_name`, `template` or `template_url`, `environment`, `files`,
  `parameters`, `timeout_mins`, `disable_rollback`); `StackUpdate` → `PUT stacks/{n}/{id}`
  (*Change Stack Template*); `StackCheck`/`StackSuspend`/`StackResume` → `POST
  stacks/{n}/{id}/actions` with `{"check": null}` etc.; `StackDelete` → `DELETE stacks/{n}/{id}`.
  Heat paths take the stack's name **and** ID: both checked with `check_id` (names allow
  letters, digits, `_`, `-`, `.`). Template text can be large: check the body size.
- Polling while a stack is `*_IN_PROGRESS` (`list_page!`'s `busy`, roadmap 46); the detail
  page too.
- Slices, in order: (1) Stacks list and detail (read-only); (2) Resource Types and Template
  Versions; (3) *Check*/*Suspend*/*Resume*/*Delete*; (4) *Launch*/*Change Template* (after
  the open question). i18n for every label and status, both languages. Verify on ttcp-dev
  (check that it has Heat in the catalog; the production Horizon does) with writes only in
  dry-run unless the user says otherwise.

## 63. 🔒 Trusted client address, atomic sign-in counter, redacted session `Debug`

> ✅ **Done.** `[log] trusted_proxies` (default `1`, env `MOONLIGHT_TRUSTED_PROXIES`):
> `session::client_ip_from(headers, name, trusted)` joins every header line into one list and
> takes the entry `trusted` places from the right (leftmost when shorter, leftmost for `0`); used by
> `client_ip()` (logs and `throttle::keys`) and the cross-origin warning in `server/mod.rs`.
> `Throttle::failed` counts with moka's `entry().and_upsert_with`; the module comment notes the
> remaining `blocked`/`failed` burst gap. `Session` has a hand-written `Debug` with
> `token: "********"`. `settings::origin_of` uses `url::Url::origin()` and returns an error for an
> unparsable `public_url`. Old cookies: `logged_in_at` lost its `serde(default)`, so a cookie
> without it no longer decodes and signs out once (the simpler option). Documented in
> `CONFIGURATION.md` (core settings table) and `moonlight.conf.example`. Tests: hops with 0, 1, 2
> and 5 trusted proxies, single value, several header lines (`session.rs`); 10 parallel `failed`
> count 10 (`throttle.rs`); `Debug` hides the token; a cookie without `logged_in_at` is refused;
> origin with `:443`, `:80`, `:8443`, user info and upper case; default, file and env values of
> `trusted_proxies` (`settings.rs`). Nothing left; no UI change, so no browser check.

Follow-up of items 49 and 50, from the code review of October 2026.

**Goal.** Close the gaps the review found in the sign-in and session code:

- **Spoofable client address.** `session::client_ip_from` takes the **leftmost** entry of
  `[log] client_ip_header` (e.g. `X-Forwarded-For`). Proxies append the address they saw on
  the right; whatever is to the left was sent by the client. So the per-address throttle
  (`throttle::keys`) can be dodged by changing the header on each attempt, an attacker can lock
  out another user's address by sending it, and the sign-in and write logs record a forged
  `client`. The per-username counter still holds.
- **Racy counter.** `Throttle::failed` reads the counter and writes it back in two steps;
  parallel failed sign-ins overwrite each other and are undercounted.
- **Token in `Debug`.** `session::Session` derives `Debug`, token included. Nothing prints it
  today, but `settings::Session` already hides `cookie_key` (test `the_cookie_key_is_never_printed`)
  and the session cookie should get the same protection.
- **`public_url` origin.** `settings::origin_of` keeps an explicit default port:
  `https://cloud.example:443/` becomes `https://cloud.example:443`, which never matches the
  `Origin: https://cloud.example` browsers send, so every POST would get a 403.
- **Old cookies.** `Session::logged_in_at` defaults to `Utc::now()` on every read of a cookie
  that lacks it, so `[session] timeout_minutes` never applies to it (the token's own expiry, about
  1 h, still does). Low: only cookies from before item 49.

**Implementation.**

- `[log] trusted_proxies` (number of proxies that append to the header, counted from the
  right): `client_ip_from(headers, name, trusted)` returns the entry `trusted` places from the
  right, or the leftmost one when the list is shorter. Settings in `server/settings.rs`
  (`MOONLIGHT_TRUSTED_PROXIES` in the env table), `config::Config`, `CONFIGURATION.md` and
  `moonlight.conf.example`. **Open question:** the default, `1` (the usual single balancer)
  or `0` = keep today's leftmost behaviour for compatibility. Single-value headers
  (`X-Real-IP`) work with `1`.
- `throttle.rs::failed`: moka's atomic `self.failures.entry(k.clone()).and_upsert_with(|e|
  async move { e.map_or(1, |e| e.into_value().saturating_add(1)) })`. The check-then-call gap
  (a burst of parallel attempts all passing `blocked` before any fails) stays: it allows at
  most the limit plus one burst; say so in the module comment.
- `session.rs`: a manual `impl Debug for Session` printing `token: "********"` (like
  `model::Hidden`), plus a test next to the existing ones.
- `settings.rs::origin_of`: use `url::Url::parse(u)?.origin().ascii_serialization()` (`url`
  is already a dependency); it drops default ports and user info. Test with `:443`, `:80`,
  `:8443` and upper case.
- Old cookies: in `session::current`, when `logged_in_at` was defaulted, store the cookie again
  so the timeout counts from that first read (as its doc comment already claims), or drop the
  `serde(default)` and let such cookies sign out once. Pick the simpler one.
- Tests: rightmost hop with 0, 1 and 2 trusted proxies and a short list; concurrent
  `failed` calls (`tokio::join!` of 10) count 10; `Debug` hides the token; the origin cases.

## 64. Neutron name lookups filtered by project (admins fetch the whole cloud)

> ✅ **Done.** In `server/fetch.rs`: `networks_raw` and `subnets_raw` are gone.
> `visible_networks(os, project_id)` (own, `shared=true`, `router:external=true`, merged by ID)
> replaces the three hand-written copies and every name lookup (instance,
> router, floating IP, subnet details, Routers, Floating IPs, *Subnets* choices).
> `net_lookups` adds the subnets: `tenant_id` and `shared=true` with the networks, then, **for
> admins only** (`os::token_is_admin`), by `network_id` for each visible network whose subnets
> are still missing (`mapping::networks_without_subnets`, tested): the admin project's external
> networks. Neutron hides those subnets from everyone else, so for members that round cost
> three empty calls on ttcp-dev and was dropped. Used by Networks, Topology, router, port and
> load balancer details and the LB member choices; *Networks* choices (launch, ports) take own
> and shared networks and subnets only. `get_subnet` and `get_router` pass the project.
>
> Measured on ttcp-dev as `admin2` (role `power_user`, project with 7 visible networks):
> Networks 5 calls · 0.18 s (8 · 0.39 s with the unconditional second round), Routers 4 · 0.32 s,
> Floating IPs 5 · 0.23 s, Topology 9 · 0.67 s, router detail 7 · 0.25 s. External network names
> resolve (router gateways show `public-alh1`, `public-mad1`); the subnets of external networks
> show as IDs, as before, because Neutron doesn't show them to a member.
>
> Measured again on 2026-10-27 with `admin2` now holding `admin` (same project): the second
> round runs for the 5 external networks whose subnets weren't fetched, and their subnets are
> named (`subnet-195-235-141-16`, `megatros-ext-subnet-alh1`…). Networks 10 calls · 0.29 s,
> Topology 14 · 0.39 s, Routers 4 · 0.15 s, Floating IPs 5 · 0.16 s. Against the old unfiltered
> lists (a temporary probe on the Networks page, 6 loads, both sets fetched each time): the old
> `GET /networks` + `GET /subnets` returned 96 networks and 103 subnets, 138.8 kB of JSON, in
> 309–606 ms; the filtered lookups return 7 and 7, 9.8 kB (14× less), in 282–367 ms with
> 10 calls instead of 2. The gap grows with the cloud, since the old lists hold every project.

**Goal.** Several pages fetch every network and subnet the token can see only to turn IDs into
names. For admins Neutron returns **every project's** resources (AGENTS.md §6), so on a large
cloud each Instances, Volumes, Routers or Floating IPs load downloads the whole cloud's
networks. The main lists are already filtered; the lookups aren't.

**Implementation.**

- `server/fetch.rs`: `networks_raw(os)` (unfiltered, about 11 callers) and the inline
  `list_all!(…subnet::list, "subnets")` calls (`networks`, `ChoiceSet::LbMemberTargets`,
  `ChoiceSet::LbMemberSubnets`) while `subnets_raw` exists.
- Add `visible_networks(os, project_id)`: own (`tenant_id`) + `shared=true` +
  `router:external=true`, merged with `merge_by_id`. That code is written out three times
  today (`networks`, `topology`, `ChoiceSet::LbMemberSubnets`): replace all three. Subnets the
  same way (own + those of the visible networks, or `tenant_id` + shared), in a
  `visible_subnets`.
- Switch the lookups to them. Mind the call counts passed to `timed` (3 calls instead of 1).
- Check: names of external and shared networks still resolve (floating IP pools, router
  gateways); compare the lists before/after on ttcp-dev as admin and as a member, and give the
  measured times and reply sizes.

## 65. `api.rs` server-function helper, automatic call counts, review cleanups

> ✅ **Done.** `api.rs`: SSR-only `scoped(name, |s, c| …)` (session, scoped connection,
> `REQUEST_TIMEOUT`, call counter) and `scoped_id(name, id, |s, c, id| …)`, which runs `check_id`
> first; `cfg()` replaces `config::state().config`. 54 server functions use them (999 → 923
> lines). `fetch.rs`: calls are counted, not typed. A task-local `CALLS` counter is set up per
> server function by `fetch::counting` (inside `scoped`); every request goes through `counted(…)`
> (all 28 `query_async` sites and the macros), `spawn_counted` carries the counter into
> `JoinSet` tasks, and `timed(t, data)` reads it. `NETWORK_CALLS`, `NetLookups::calls` and the
> page counts of `km_all` and the identity fetchers are gone. `list_all!` is `list_where!` with
> an empty filter. Test `timed_counts_every_request_of_the_call` (joined and spawned calls, a
> fresh counter per call). Cleanups: `os::scoped_key`, `os::hash_key` (also used by
> `throttle::keys`; same keys as before), `token_roles` maps over `token_role_names` with one
> doc comment, and `actions::each_secret` walks the JSON for `mask_secrets` and `wipe_secrets`.
> On ttcp-dev the counts equal the old hand-typed ones: Overview 3 + 1, Instances 4, Images 2,
> Key Pairs 1, Server Groups 1, Volumes 2, Snapshots 2, Groups 4, Group Snapshots 3, Routers 4,
> Security Groups 1, Floating IPs 5, Networks 10 and Topology 14 (as admin, item 64), network
> detail 5, security group detail 2, image detail 2. Not committed: the item suggests one commit
> per bullet.

**Goal.** Less repeated code, so new panels are shorter to write and harder to get wrong. No
behaviour change.

**Implementation.**

- `src/api.rs`: 51 server functions repeat `os::within(os::REQUEST_TIMEOUT, "name", async move {
  let (s, c) = ctx().await?; … }).await?`, and 24 repeat `check_id(&id)?` with the same
  comment. Add an SSR-only helper, e.g. `scoped(name, |s, c| async move { … })`, and
  `scoped_id(name, &id, …)` that checks the ID first. Also one `fn cfg() -> &'static Config`
  instead of 25 copies of `crate::server::config::state().config` (`get_session_info` has 7).
  Keep the `#[server]` fns themselves: they are the API.
- `server/fetch.rs`: 36 call counts passed to `timed(t, N, …)` are typed by hand and drift
  when a fetch changes. Count them instead: e.g. a small `Calls` counter (`AtomicU32`) the
  `list_all!` / `list_where!` / `get_one!` macros bump, read by `timed`. Rewrite `list_all!`
  as `list_where!` with an empty filter.
- Cleanups found in the same review:
  - `os.rs`: the scoped cache key `hash(&[token, project, region])` built in `forget`,
    `scoped_to` and `capabilities`: one `scoped_key` fn. The doc comments of `token_role_names`
    and `token_roles` are merged into one (the "lowercase" sentence belongs to `token_roles`);
    `token_roles` can map over `token_role_names`.
  - `actions.rs`: a stray doc line about `SECRET_KEYS` sits above `parse_access_rules`;
    `mask_secrets` and `wipe_secrets` walk the JSON the same way, so one walker taking a closure.
  - `throttle::keys` hashes usernames with `os::token_key`: rename it to a general
    `os::hash_key` (or add one).
- Done when clippy (both targets) and the tests pass unchanged; one commit per bullet makes
  review easier.

## 66. Short per-project cache for name lookups (flavors, images, networks, volumes)

> ✅ **Done.** `config::AppState::lookups`: a `moka` cache of `Arc<Vec<Value>>`, keyed by
> `os::scoped_key` (hash of token, project, region) + `/` + the list's name, weighed by item
> count (`LOOKUP_ITEMS` = 200 000 items over every session), time to live `[cache]
> lookup_seconds` (default 30, `0` = off; `Config::lookup_ttl`, documented in
> `CONFIGURATION.md` and `moonlight.conf.example`). In `fetch.rs`, `lookup(name, fut)` wraps
> only name lookups: flavors, images and volumes of Instances and instance detail, networks of
> instance detail, Routers, Floating IPs, floating IP and subnet details, and volumes of
> Snapshots, group snapshot and snapshot details. A page's main list, `net_lookups` (the
> Networks page) and dialog choices stay uncached. The session scope travels in the task-local
> of item 65 (`fetch::serving(scope, …)`, set by `api::scoped`), and only successes are kept.
> `fetch::forget_lookups` empties a scope after a successful write (`run_action` with
> `[writes] mode = on`) and in `os::forget` at logout. Tests: `cached_lookups_skip_the_request_until_they_expire`,
> `without_a_scope_lookups_are_not_cached`, and the setting's default and `0` in `settings.rs`.
> Measured on ttcp-dev (admin, project pokemon): Instances 4 calls · 0.67 s on the first load,
> 1 · 0.23 s on the second, 4 again after 32 s; Routers 4 → 1; Floating IPs then 2 (networks
> reused from Routers); Snapshots 1 (volumes reused). The clearing after a write is not
> exercised in the browser (no write submitted). **Replicas:** the cache is per process, like
> `connections` and `capabilities`. Several replicas each fill their own (fewer hits), and a write
> clears only the replica that served it, so without session affinity another replica can show
> an old name for up to `lookup_seconds`. A shared cache (e.g. Redis) would be a new item.

**Goal.** Each list page fetches its lookup lists again on every load and every refresh poll
(the Instances list makes 4 calls, 3 of them only for names). Flavors, images, networks and
volumes change rarely compared with how often pages load. A cache of 30 to 60 s would remove
most of those calls without users noticing stale names.

**Implementation.**

- `config::AppState`: a `moka` cache keyed like `connections` (hash of token, project,
  region) plus the lookup's name, value `Arc<Vec<Value>>`, `time_to_live` 30 to 60 s. Keyed by
  token, so one user never sees another's lookups (visibility differs per role).
- `fetch.rs`: wrap only the **lookups** used for names (`flavors`, `images_raw`,
  `visible_networks` from item 64, `volumes_raw` when it is a lookup). Never the main list of
  a page, and never anything a write just changed: after `run_action` succeeds, invalidate the
  session's entries (or skip the cache when `data_version` changed).
- `os::forget` drops them at logout, like `capabilities`.
- `Timed.calls` then counts only real calls (item 65 makes that automatic).
- **Open question:** the TTL, and whether to make it a setting (`[cache] lookup_seconds`). Also
  check memory: images can be thousands of entries on public clouds.
- Measure on ttcp-dev: calls and time for Instances before and after, first and second load.

## 67. 🔒 Test that every `OsAction` path parameter goes through `check_id`

> ✅ **Done.** Instead of a separate `samples()` list, the check runs on the actions the tests
> already build. In `server/actions.rs` tests, `dry()` calls `assert_paths_checked`: each string
> of the action, one at a time, becomes `zz/zz` (a `/`; dot segments would be normalised away
> by the preview URL), and the action must then fail `check_ids` or `apply`, or keep the marker
> out of every request path; otherwise the test names the variant, the field and the path.
> Completeness, the open question: `every_action_has_a_dry_run_test` reads every variant name
> from serde's unknown-variant error (no exhaustive match, no new dependency) and fails for any
> variant not mentioned as `OsAction::Name` in the tests module. It found 8 (`VolumeUpdate`,
> `SnapshotUpdate`, `NetworkUpdate`, `SubnetCreate`, `SubnetUpdate`, `RouterSetGateway`,
> `SecurityGroupCreate`, `SecurityGroupUpdate`), now covered by
> `renames_subnets_gateways_and_security_groups` with method, path and body. No path parameter
> slipped through `check_ids`, so nothing in the code needed fixing. To check that the test
> detects one, `check_ids` was briefly made to skip `id`: 30 tests failed, each naming the field
> (e.g. `/ImageDelete/id` reaching `/images/zz/zz`). Limit: a variant that a test mentions but
> never dry-runs counts as covered.

**Goal.** Item 48 refuses IDs that would change a request path (`/`, `?`, `%`, `..`). For
writes, `OsAction::check_ids` (`model.rs`) decides which fields to check **by their JSON names**
(`id`, `*_id`, `*_ids`, `kind`, and `name` for key pairs). A new action whose path parameter
is named another way (`pool`, `stack_name`, Heat's names in item 62) would skip the check
without any test failing.

**Implementation.**

- In `server/actions.rs` tests: for a sample of **every** `OsAction` variant (a
  `fn samples() -> Vec<OsAction>`), serialise it, set every string to a marker such as
  `"x/../y"`, deserialise it back, and assert: either `check_ids()` refuses it, or no
  request that `apply` builds in dry-run (`dry(...)`) has the marker in its path. A field that
  reaches a path without being checked then fails the test with the variant's name.
- Keep `samples()` complete: build it with an exhaustive `match` on a dummy value so a new
  variant fails to compile until it has a sample (or a `strum`-like helper; no new dependency
  unless needed). **Open question:** whether that exhaustiveness trick is worth it, or a
  count assertion is enough.
- Fix whatever the test finds (rename the field or add it to `check_ids`), each with a
  comment naming the path.

## 68. DNS (Designate): zones, record sets, reverse DNS of floating IPs

> 🔗 **Issue:** [#5]
>
> ⏸ **Postponed (2026-11-03).** The user said this cannot be implemented for now; no reason was
> recorded beyond what the goal says (the service is not on the production cloud, so it could only
> be tested on another cloud or with fixtures). Nothing is started. It stays out of `Next:` until
> the user reopens it.

**Goal.** designate-dashboard's panels for clouds with Designate: Project › DNS › *Zones*
(Name, Type, Status, Action; *Create Zone* with name ending in a dot, description, email, TTL,
type `PRIMARY` or `SECONDARY` with masters), a zone detail page (Overview · Record Sets) with
*Create Record Set* (type A, AAAA, CNAME, MX, NS, PTR, SRV, SSHFP, TXT; name, description,
TTL, one record per line), *Update* and *Delete* per record set, and *Reverse DNS* (the PTR
record of each of the project's floating IPs, set or unset). Not on the production cloud: test
it on another cloud or with JSON fixtures only.

**Implementation.**

- SDK feature `dns` (add it to `openstack_sdk` in `Cargo.toml`): `dns::v2::zone::{list, get,
  create, set, delete}`, `dns::v2::zone::recordset::{list, get, create, set, delete}` and
  `dns::v2::reverse::floatingip::{list, get, set}`. Check the `pub mod` lines first (AGENTS.md
  §6) and whether lists are `Pageable` (Designate pages with `links.next`).
- Opt-in plugin: `model::Plugin::Dns` (`dns`), menu entry under Network (designate-dashboard's
  place) with `Requires::All(&[Requires::Plugin(Plugin::Dns), Requires::Service("dns")])`,
  `plugin_enabled(Plugin::Dns)?` in the server functions, actions listed in `OsAction::plugins`.
- Read-only first (recipe in AGENTS.md: model, pure mapper tested with Designate-shaped JSON,
  `fetch.rs`, `api.rs`, pages), then the writes: `ZoneCreate`, `ZoneUpdate`, `ZoneDelete`,
  `RecordSetCreate`, `RecordSetUpdate`, `RecordSetDelete`, `FloatingIpPtrSet` (unset sends
  `ptrdname: null`), each with a dry-run test of its body. Validation in `model` (zone and record
  names end in `.`, email, TTL ≥ 1, records valid for the type).
- Designate writes are asynchronous (`PENDING` until the backend applies them): reuse
  `poll_while_busy` on the zone and record set statuses.
- **Open question:** whether to show *Reverse DNS* on the Floating IPs page (a column and a row
  action) instead of a separate panel, as Horizon does it in its own panel.

## 69. Object Store (Swift): containers and objects

> 🔗 **Issue:** [#6]
>
> ⏸ **Postponed (2026-11-03).** The user said this cannot be implemented for now; no reason was
> recorded beyond what the goal says (the service is not on the production cloud, so it could only
> be tested on another cloud or with fixtures). Nothing is started. It stays out of `Next:` until
> the user reopens it.

**Goal.** Horizon's Project › Object Store › *Containers*: the containers in a left list (name,
object count, size, public or private), the selected container's objects and pseudo-folders on
the right with breadcrumbs, *Create Container* (name, public access), *Create Folder*, *Upload
File*, *Download*, *View Details*, *Edit* (replace the content), *Copy*, *Delete* (objects,
folders and empty containers), and the container's public URL when it is public. Not on the
production cloud.

**Implementation.**

- SDK feature `object_store`: `object_store::v1::account::get` (container list, `?format=json`),
  `container::{get, head, create, set, delete}`, `object::{get, head, put, set, delete}`. The
  account path is the catalog endpoint (`AUTH_<project>`), which the SDK resolves.
- Opt-in plugin `Plugin::ObjectStore` (`object-store`), gated as in item 68 with
  `Requires::Service("object-store")`.
- Folders are object name prefixes: list with `prefix` and `delimiter=/`; *Create Folder* puts an
  empty object named `folder/`.
- Uploads and downloads stream through the server, never buffered whole: a dedicated axum route
  (like `server/downloads.rs`) rather than a `#[server]` fn, with a size limit and Horizon's
  `SWIFT_FILE_TRANSFER_CHUNK_SIZE` as `[object_store] chunk_size` (document it in
  `CONFIGURATION.md` and `moonlight.conf.example`). Uploads are writes: they go through
  `OsAction`/`Exec`, so dry-run previews the request without the body.
- Public access is the container read ACL `.r:*,.rlistings` (`X-Container-Read`); show and copy
  the public URL.
- Shares the upload machinery with item 45 (*Create Image* from a file): build whichever comes
  first so the other reuses it.

## 70. Shares (Manila): shares, snapshots, share networks

> 🔗 **Issue:** [#7]
>
> ⏸ **Postponed (2026-11-03).** The user said this cannot be implemented for now; no reason was
> recorded beyond what the goal says (the service is not on the production cloud, so it could only
> be tested on another cloud or with fixtures). Nothing is started. It stays out of `Next:` until
> the user reopens it.

**Goal.** manila-ui's Project › Share panels: *Shares* (Name, Size, Status, Protocol, Visibility,
Share Network; *Create Share* with protocol, size, share type, AZ, share network, metadata;
*Edit*, *Extend*, *Manage Rules* (access rules: ip, user, cert, cephx with read-write or
read-only), *Delete*), *Share Snapshots* (create, edit, delete, create a share from one),
*Share Networks* (Neutron network and subnet; create, edit, delete) and *Security Services*.
The share detail shows its export locations. Not on the production cloud.

**Implementation.**

- **Not in the SDK** (gtema 0.22 has no shared file system crate): raw calls with
  `actions::JsonRequest` for writes and a GET helper in `fetch.rs`, as Trunks (item 5, slice 3)
  and Barbican (item 55) do. The catalog type is `sharev2`; it needs version discovery and an
  `X-OpenStack-Manila-API-Version` microversion header (Manila's own header name).
- Opt-in plugin `Plugin::Shares` (`shares`), gated with `Requires::Service("sharev2")`.
- Slices: shares read-only with export locations → share writes and access rules → snapshots →
  share networks → security services. Dry-run tests for every body.
- **Open question:** which Manila microversion to pin (manila-ui uses the highest it knows); the
  minimum should cover share types by ID and `share_group_id`.

## 71. Container Infra (Magnum): clusters and cluster templates

> 🔗 **Issue:** [#8]
>
> ⏸ **Postponed (2026-11-03).** The user said this cannot be implemented for now; no reason was
> recorded beyond what the goal says (the service is not on the production cloud, so it could only
> be tested on another cloud or with fixtures). Nothing is started. It stays out of `Next:` until
> the user reopens it.

**Goal.** magnum-ui's Project › Container Infra: *Clusters* (Name, Template, Status, Health,
Master and Node counts; *Create Cluster* wizard with template, keypair, sizes, flavors, network
options and labels; *Resize* the node count, *Upgrade* to another template, *Show Certificate*
and *Sign Certificate* for `kubectl`, *Delete*) and *Cluster Templates* (create from scratch or
by copying, edit, delete). Not on the production cloud.

**Implementation.**

- SDK feature `container_infra`: `container_infrastructure_management::v1::cluster::{list, get,
  create, set, delete}`, `cluster::action::{resize, upgrade}`, `cluster::nodegroup::*`,
  `clustertemplate::{list, get, create, delete}` and `certificate`. Magnum needs the
  `OpenStack-API-Version: container-infra <v>` header for actions (1.7+ for resize).
- Opt-in plugin `Plugin::ContainerInfra` (`container-infra`), gated with
  `Requires::Service("container-infra")`.
- *Create Cluster* uses the wizard (item 2); cluster status moves for minutes
  (`CREATE_IN_PROGRESS`), so the list and detail poll while busy.
- Downloading a kubeconfig is a read that signs a CSR (`POST /certificates`): ask before adding
  it (AGENTS.md §1.3), as it would be a POST outside `OsAction`.

## 72. Instances list: the *Age* column wraps onto two lines so the table fits (Spanish)

> ✅ **Done.** `i18n::age_parts` returns the units (`["3 semanas", "2 días"]`, never empty) and
> `age` joins them. `widgets::age_cell` / `age_cell_since` render each unit in a `nowrap` span
> with the comma kept on the first, so the cell breaks only between units; used by the
> Instances *Age* column (its `nowrap` class is gone) and the Overview's *Usage Summary*. That
> alone left the Spanish table 83 px too wide at 1512 px, so `.table th` no longer has
> `white-space: nowrap`: the auto layout wraps headers at spaces only when a table would scroll
> sideways (`.th-sort` keeps `text-align: inherit`). Measured on ttcp-dev at 1512 px:
> Spanish `scrollWidth` 1553 → 1470 = `clientWidth`; English 1470 = 1470 with no header
> wrapped. Test: `age_parts_are_the_units_that_age_joins`. The open question (target width)
> was settled at the user's 1512 px screen; narrower screens still scroll.

**Goal.** In Spanish (and any longer language), the Instances table is wider than the page and
scrolls sideways. One cause is the *Age* column (*Antigüedad*): its value is two units
(`3 semanas, 2 días`) kept on one line. Let it break after the comma, one unit per line, so
the column is as narrow as its longest unit and the table fits the width at common screen sizes,
as it does in English. Never break inside a unit (`3` / `semanas`).

**Implementation.**

- `src/pages/instances.rs`: the *Age* column (`col(K::Age, …)`) has `.class("nowrap")`.
  Drop it and render the parts of the age as separate pieces that may wrap between them and
  not inside: e.g. `i18n::age` gains a variant returning the parts (`age_parts(lang, secs) ->
  Vec<String>`, with `age` joining them with `", "`), and the cell renders each part in a
  `<span class="nowrap">`, the comma after the first part. A non-breaking space inside each
  part (`3\u{a0}semanas`) is the CSS-free alternative; pick one when building.
- The same cell on the Overview's *Usage Summary* (`pages/overview.rs`, `age(l, s.uptime)`)
  for consistency; the instance detail (`instance_detail.rs`, a key/value row) needs no change.
- Check the other long Spanish headers of the table while there (`Zona de disponibilidad`,
  `Estado de energía`, *Task*): `.table th` is `white-space: nowrap` (`style/main.css`). If
  the table still overflows after the *Age* change at 1440 px, consider letting headers wrap
  at spaces (`th { white-space: normal }` for those columns, or a `th.wrap` class) rather than
  shortening the labels. **Open question:** the target width (1440 px? 1280 px?).
- Tests: `age_parts` in `i18n.rs` (one and two parts, singular and plural, both languages; that
  `age` still joins them as today). Verify in the browser in Spanish and English at the target
  width: `.table-wrap` has no horizontal scroll (`scrollWidth <= clientWidth`).

## 73. Networks list: no selection checkbox on networks the project can't change (external, shared)

> ✅ **Done.** `pages/lists.rs`: `network_bulk_key` (only `NetworkRow::owned`, the flag that
> also hides the row menu) and `security_group_bulk_key` (not the `default` group, which has no
> *Delete*). The other `key!(id, name)` lists only hold the project's own resources. Tests in
> `lists.rs` (`only_owned_networks_…`, `default_security_group_…`). On ttcp-dev: the four
> external networks and `t2c-cert-al-service-tenant` show a disabled checkbox, *Select all*
> picks only `route-1` and `route-2` (*Delete Networks (2)*), and `default` is disabled on
> Security Groups.

**Goal.** On Project › Network › Networks, external networks and networks shared from other
projects have no row actions (no *Edit Network*), but their selection checkbox is enabled, so
they can be picked for *Delete Networks* and the delete then fails in Neutron. Disable the
checkbox on those rows, as the Images list already does for images the project doesn't own.

**Implementation.**

- `src/pages/lists.rs`, the Networks `list_page!`: the bulk key is `key!(id, name)` (every
  row selectable). Use `|n: &NetworkRow| n.owned.then(|| (n.id.clone(), n.name.clone()))`,
  like the Images list (`i.owned_by_project.then(…)`). `NetworkRow::owned` is the same flag
  `ops::network_items` uses to hide the row menu, so the checkbox and the menu agree. A `None`
  key already renders a disabled checkbox (`table::Select`), so nothing else changes.
- While there, check the other lists whose bulk key is `key!(id, name)` for rows that can't be
  deleted either: the `default` security group (`ops::security_group_items` gives it no
  *Delete*) is the likely one; others list only the project's own resources.
- Test: the key function as a named fn (e.g. `network_bulk_key`) with an owned and a shared
  row, next to the list. Verify on ttcp-dev: the external networks (`public-alh1`, …) show a
  disabled checkbox and *Select all* skips them.

## 74. Network Topology: tell external and shared networks apart from the project's own

> ✅ **Done.** The user chose a hatched fill plus a badge. `TopoNetwork::owned` (new, from
> `project_id`/`tenant_id`; `TopologyInputs::project_id`) lets `NetKind::of` return `[Own]` or
> the marks `External` (`router:external`) and `Shared` (another project's network; on an
> external network, Neutron's `shared` flag). A network that is both gets both badges, and both
> stripe directions overlap into a cross-hatch (user request). Each mark draws stripes
> (`<pattern>`s `topo-hatch-ext` / `topo-hatch-shared` in the canvas `<defs>`) over the network's
> own colour and a badge (globe / share glyph on a `--surface` disc). The badges stack in the
> top cap of a bar and run along the start of a pill. At the user's request the Topology bars
> are now pills like the Graph's (`rx = bar_w / 2`). The label gets a stroke in the network
> colour so the stripes don't cut through it. The node's `aria-label` adds the kinds
> (`net_label`), and a legend in `.topo-meta` lists the kinds on screen (`legend_kinds`; hidden
> when all are own, and in *List*). The list and tooltip share `net_kind_text` (*External* ·
> *Shared*). CSS uses tokens only. Tests: `net_kind_marks_…`, `legend_lists_only_…`,
> `net_kind_text_joins_both_flags` in `topology.rs`, `owned` in the mapping test. Checked on
> ttcp-dev in both views, light and dark: `public-dummy-alh1` (external + shared) has two badges
> and the cross-hatch. Keyboard focus and the tooltip were not re-checked by hand (their code is
> unchanged).

**Goal.** In Project › Network › Network Topology, both the *Topology* view (vertical network
bars) and the *Graph* view (network pills) draw every network the same way: one colour per
network from the AZ pill palette (`net_style(name)` hashes the name). Only the hover tooltip
says *External* or *Shared*. Make it visible at a glance which networks are the project's own
and which are external (provider/floating IP networks) or shared from another project, in both
views, in light and dark mode, and without relying on colour alone (accessibility).

**Implementation.**

- `src/pages/topology.rs`: the bars (`TopologyView`, `rect class="topo-bar"` around line 400)
  and the pills (`GraphView`, line ~510) get a class from `TopoNetwork::external` /
  `shared` (already in the model and mapped): e.g. `topo-net ext` / `topo-net shared`.
  Proposed look (to confirm in the browser): keep each network's own colour, and add a marker
  that doesn't depend on hue: a dashed or double outline plus a small badge (a globe glyph for
  external, a share glyph for shared) at the top of the bar / start of the pill; the label gets
  the same word as the tooltip for screen readers (`aria-label` on `Node`).
- A small legend in `.topo-meta` (own · external · shared), only listing kinds that appear.
- The networks table under the views (line ~624) shows *External* but not *Shared*: use the
  same wording as `TopoTip` (both, joined with ` · `).
- CSS in `style/main.css` (`/* Network topology */`, `.topo-bar`): new rules with tokens on
  `:root` as `light-dark(…)`, no hex in rules (AGENTS.md §7).
- **Open question:** badge + outline vs. a hatched fill (an SVG `<pattern>`) for external
  networks; and whether own networks should instead be the ones highlighted. Decide with the
  user on the test cloud (ttcp-dev has external `public-alh1`, `public-mad1`,
  `public-dummy-alh1` and shared `t2c-cert-al-service-tenant`).
- Tests: the class/legend choice as a pure fn of `TopoNetwork` (e.g. `net_kind(&n) ->
  NetKind`) unit-tested; `topo_layout` tests unaffected. Verify both views and both themes in
  the browser, plus keyboard focus and the tooltip.

## 75. Key Manager: ACL management for secrets (and containers)

> ✅ **Done (2026-10-29).** Secrets and containers. Settled by the user: user IDs typed (no
> picker), actions hidden unless allowed; containers and an "in use" warning added on request.
>
> Built: `model::KmAcl` (users, `project_access`, `user_names`, `can_edit`, `in_use`) in
> `SecretDetail.acl` and the new `ContainerDetail { container, acl }` (`get_container` returns it).
> Writes: `SecretAclSet`/`ContainerAclSet { id, project_access, users }` → `PUT
> v1/{secrets,containers}/{id}/acl` with `{"read": {"project-access", "users"}}` (replaces the
> ACL; `actions::acl_put` checks each user ID) and `SecretAclDelete`/`ContainerAclDelete` →
> `DELETE …/acl`; dry-run test `secret_acl_set_and_reset`. Reads: `fetch::km_acl` names users
> (soft `GET v3/users/{id}`, parallel, at most 20; 403 or deleted → ID). `can_edit` from
> `model::can_edit_secret_acl` (creator or `admin`, Barbican's default policy) in `get_secret` /
> `get_container`. Menus (`ops::secret_detail_items`, `ops::container_detail_items`, shared
> `acl_items`): *Edit Access* (project-access checkbox, user IDs parsed by
> `model::parse_user_ids`, *Nothing changed* when untouched; on containers a note that each
> secret has its own ACL and a load balancer needs both), *Reset Access* (only when an ACL is
> set; lists the users who lose access). Cards: `AclRows` (names with IDs, *Private* badge) on
> both detail pages.
>
> **What uses it.** Octavia never registers a Barbican consumer (upstream: its API calls
> `set_acls` then `get_cert(check_only=True)`, and the amphora path also uses `check_only=True`;
> only the legacy driver registers, with `check_only=False`), so on ttcp-dev an active TLS load
> balancer left every consumer list empty. With the `load-balancer` plugin, the detail pages ask
> Octavia: the project's listeners and pools whose certificate refs point at the resource,
> directly or (for a secret) through a container (`mapping::octavia_cert_refs`,
> `mapping::octavia_uses`, `fetch::octavia_cert_refs`, soft) → `KmAcl.octavia`, a list of
> `OctaviaUse` shown under *Consumers* as *Load balancers using it* (load balancer linked,
> listener or pool, *Through Container* linked); "No service is registered" only shows when
> both lists are empty. `KmAcl.in_use` keeps Barbican's own consumers. Both dialogs warn when
> either is non-empty, pointing at *Consumers* (`ops::in_use_warning`). Tests for each helper
> and `access_dialogs_warn_when_something_uses_it`. Verified with a second `moonlight-test-lb`
> (subnet `prj-test-a-tenant`, the first one and the stack had been deleted): the container page
> lists it (load balancer linked, *Listener*, its ID as name), the secret page adds *Through
> Container* `moonlight-test-tls` (linked), and *Edit Access* shows the warning; the secret
> page took 8 OpenStack calls, 0.64 s. After the first load balancer was deleted, Octavia's
> user stayed on the container's ACL: leftover entries are normal, the table is what tells.
>
> Checked on ttcp-dev (project pokemon), with the user's go-ahead: secret `moonlight-test-key`
> made private with an extra user and restored; load balancer `moonlight-test-lb` created from
> Moonlight (TLS listener on container `moonlight-test-tls`, *Active* in about 1.5 min, left
> running); the container's and its secrets' dialogs then showed the warning; container *Edit
> Access* adding a user and restoring (`PUT …/containers/{id}/acl` accepted, card refreshed).
> The container already had user `3d0246…` (very likely Octavia's) from earlier TLS tests. Not
> submitted: *Reset Access* (it would remove that user). Detail pages: 6–8 OpenStack calls,
> under 0.25 s.

**Goal.** Let the owner of a Barbican secret decide who can read it, from the secret's detail
page. Today item 55 shows the `read` ACL read-only (*Access Control* card: *Project access*
yes/no, *Users with read access* as raw user IDs). Barbican's default is that every user with a
role in the project can read the secret; the ACL narrows that (`project-access: false`, the
secret becomes *private* to its creator and the listed users) or widens it to named users of
other projects (e.g. a service user such as Octavia's or Magnum's, or a colleague). Neither
Horizon nor barbican-ui offers this; the `openstack acl …` CLI is what users use now.

What the user sees:

- The *Access Control* card lists the users **by name** (ID as fallback, linked to the
  Identity user page when the viewer is an admin) and a badge *Private* when
  `project-access` is `false`.
- *Edit Access* on the secret's menu (`DetailHeader items`), a `Dialog::form`: a checkbox
  *Every member of the project can read it* (`project-access`) and a user picker for the users
  with read access. Preselected with the current ACL; *Nothing changed* when untouched.
- *Reset Access* (back to Barbican's default: project access, no users): destructive-style
  confirmation (`Dialog::confirm`, lists the users who lose access), only when an ACL is set.
- The same card and dialogs on the container detail page (containers have their own ACL,
  `v1/containers/{id}/acl`; Octavia needs read access to the container **and** its secrets,
  so the container dialog says so). **Open question:** do containers in the same slice, or
  secrets first.

**Implementation.**

- API (Barbican v1 ACLs): `GET v1/secrets/{id}/acl` (already read by `fetch::secret`),
  `PUT v1/secrets/{id}/acl` with `{"read": {"project-access": bool, "users": [ids]}}` replaces
  the whole ACL, `PATCH` merges, `DELETE v1/secrets/{id}/acl` removes it (default again). Same
  paths under `v1/containers/{id}/acl`. Use `PUT` (the dialog sends the full desired state, so
  no diffing, unlike *Manage Members*) and `DELETE` for reset.
- Writes: `OsAction::SecretAclSet { id, project_access, users }`, `SecretAclDelete { id }`
  (and `ContainerAclSet` / `ContainerAclDelete`) in `model.rs`, arms in
  `server/actions.rs::apply` built with `JsonRequest::key_manager` like `SecretDelete`, listed
  in `OsAction::plugins` as `KeyManager` (`model.rs:2952`). User IDs go in the body, not the
  path, but validate them as IDs on the server (`AppError::invalid`). Dry-run tests asserting
  method, path and exact body (`every_action_has_a_dry_run_test`).
- Reads: `ContainerDetail` gets the same ACL fields as `SecretDetail` (`acl_users`,
  `project_access`; reuse `mapping::secret_acl`, maybe renamed `km_acl`), fetched with `soft()`
  in `fetch::container`. User names: resolve `acl_users` with a soft Keystone lookup (`GET
  v3/users/{id}` each, in parallel, or the cached name lookups of item 66); a non-admin gets
  403 there, so fall back to the ID.
- **User picker, open question.** `ChoiceSet::IdentityUsers` (item 57) lists the project
  domain's users, which needs Keystone admin rights; a plain member can't list users. Proposal:
  the picker when the list loads, else a text field of user IDs (comma-separated, validated as
  IDs), and help text saying where to find a user's ID. Also: users of other domains (service
  users live in `Default` or `service`) are not in that list, so keep the free-text entry for
  admins too (a combo that accepts typed IDs, if `Field::pick_many` allows it).
- Policy: Barbican lets the secret's creator and the project admin change its ACL
  (`secret_acls:put_patch` / `delete`; `rule:secret_project_admin or
  rule:secret_project_creator` in the default policy). Show the actions to everyone who sees
  the secret and let a 403 come back as the classified error (item 35 handles role-aware
  hiding in general), or hide them when the viewer is neither the creator
  (`creator_id` = session user) nor has `admin`: **open question**, proposal: hide.
- UI in `components/ops.rs` (`secret_items` at ~line 3856, `container_items` ~3918) and the
  cards in `pages/key_manager.rs` (`SecretCards`, ~line 80). i18n for every label, both
  languages (`ReadUsers`, `ProjectAccess` exist).
- Tests: mapper (ACL with users, `project-access` missing → `true`, unreadable → `None`),
  dry-run bodies of the four actions, ID validation. Verify on ttcp-dev (Barbican, writes on):
  open the dialogs and read the previews; submit only if the user asks, on a test secret, then
  check with `GET …/acl` that the result matches and that the list/detail pages stay GET-only.

## 76. Expired session: server function calls get their error, dialogs say so

> ✅ **Done (2026-10-28).** `session::require` set `302 FOUND` on every request without a valid
> session, server function calls included, so `fetch` followed it and parsed the login page: a
> dialog submitted after the Keystone token expired (about an hour) showed *error deserializing
> server function results: expected value at line 1 column 1*, and client-side page loads failed
> the same way. Now only page loads (`Accept: text/html`, `session::wants_html`, tested) get the
> 302; server function calls get leptos_axum's redirect header and the JSON `Unauthenticated`
> error, so the router's redirect hook goes to `/login`. Dialogs show *Your session has expired*
> with *Sign In* (`Phase::Expired` in `components/dialog.rs`) instead of the raw error.
> Checked in the browser: a call without the cookie returns `500` with the JSON error and
> `serverfnredirect`, a page load still `302`. The dialog's new message was not seen (the
> HttpOnly cookie can't be dropped from the page); it shows on `ErrorKind::Unauthenticated`.

Found while testing roadmap 62: Check Stack failed with that message an hour after sign-in.

## 77. Keep the session alive while the user is active (`[session] idle_minutes`)

> ✖ **Discarded** (2026-11-15, user's decision). Moonlight will not renew sessions. Every way to
> do it means holding something that can mint tokens (the password in server memory, an
> application credential or a trust), and the user doesn't want Moonlight storing credentials or
> adding any mechanism with security implications for this. A sign-in ends with its Keystone
> token, as in Horizon; operators who want longer sessions raise Keystone's
> `[token] expiration`. Nothing was built. The note below is kept as the record of what was
> considered.

**Goal.** Today a sign-in ends when the Keystone token does (about 1 h, `[token] expiration`),
even in the middle of work: the next action shows *Your session has expired* (roadmap 76) and
whatever was typed (a stack template, a launch form) is lost. The user wants the session to go
on while they are active: as long as Moonlight sees activity within a configurable window, the
token is renewed before it expires; after that much idle time, or after an absolute maximum,
the session ends as now. Horizon has nothing like it: its session ends with the token, and
operators raise Keystone's `[token] expiration` instead (still possible, and worth a line in
`CONFIGURATION.md` either way).

**Why it needs a credential.** Keystone does not extend tokens: authenticating with method
`token` returns a new token with the **same** `expires_at`. Renewing means signing in again
with something that can mint tokens. Options:

- **A. The password, held in server memory** (recommended). At sign-in (`os::login`, `v3password`)
  keep the password in a `moka` cache keyed by the session's `sha256` token key, as
  `secrecy::SecretString` (zeroised on drop), with time-to-idle = `idle_minutes`. Never in the
  cookie, never on disk, never logged (AGENTS.md §1.5–1.6 spirit). When a request finds the
  token within a lead time of expiring (say 5 min) and the password is still cached, sign in
  again, rescope, and write the new token into the cookie (server functions can set cookies
  through `ResponseOptions`); optionally revoke the old one. Lost on restart and per replica:
  then the session ends as today. Fails for users whose sign-in needs more than a password
  (TOTP, federation), who keep today's behaviour.
- **B. An application credential** created at sign-in (`POST /v3/users/{id}/application_credentials`,
  `expires_at` = the absolute maximum, deleted on logout), its secret in the encrypted cookie.
  Bound to **one project**: Moonlight rescopes per project, so switching project would need one
  credential per project or a new sign-in. Visible to the user in Identity › Application
  Credentials (roadmap 57); Keystone policy may forbid it. Not recommended.
- **C. Trusts**: also project-bound, and need the delegation API. Not recommended.

**WebSSO sessions (item 80)** can't be renewed this way: no password reaches Moonlight, and
re-authenticating with the federated token (`os::login_with_token`) keeps its `expires_at`. They
end with the token, as in Horizon (`Session::websso` tells them apart). The only renewal would be
a new trip through the identity provider (`/auth/websso/start` with the session's choice), which
is silent while the IdP's own session lasts but is a full-page redirect, so it would lose
unsaved forms just the same; out of scope unless the user asks.

**Implementation (option A).**

- Settings (`server/settings.rs`, `server/config.rs`): `[session] idle_minutes` (unset = off,
  today's behaviour; it was planned in roadmap 18 and never used) and an absolute cap, either
  reusing `timeout_minutes` (today "a sign-in lasts at most this long") or a new
  `max_minutes`. Document both in `CONFIGURATION.md` and `moonlight.conf.example`.
- Activity: what renews the idle timer. Page loads and server functions the user triggers, but
  **not** the background polling (`poll_while_busy`, roadmap 46) nor the header's periodic
  calls, or an open tab would keep the session alive for ever. Needs a way to tell them apart
  (a header the polling sets, or polling server fns that skip the touch).
- Renewal in `session::require` / `os::scoped` (`server/session.rs`, `server/os.rs`): single
  flight per session (a lock in the cache entry) so parallel requests renew once; on failure
  (password changed, account disabled) drop the cached password and let the token run out.
- Logout (`api.rs` `Logout`) and *Sign out* everywhere drop the cached password; `revoke_on_logout`
  unchanged. Password changes (roadmap 57, *Change Password*) replace it.
- Tests: pure renewal decision (`fn should_renew(now, expires_at, last_active, idle, cap) ->
  bool`) with fixed times; cache eviction on idle; no password in any `Debug`/log output.
- Verify on ttcp-dev with a short Keystone token or a large lead time; the user signs in.

**Open questions for the user.** Option A or B. Whether keeping passwords in server memory is
acceptable for the operators (it is opt-in). The defaults: idle window and absolute cap.

## 78. Result dialog: requests without numbers, and `[ui] show_requests`

> ✅ **Done (2026-10-29).** Settled by the user: the setting applies everywhere, **dry-run
> included** (off: a dry-run result only says nothing was sent).
>
> `RequestList` (`components/dialog.rs`) is an unnumbered `<ul class="requests">` (CSS
> `list-style: none; padding-left: 0`) and renders nothing when empty; the method badge stays.
> `[ui] show_requests` (`server/settings.rs` `Ui`, `server/config.rs`; no environment variable,
> like `show_error_details`), default `false`, `true` in the repo's `moonlight.conf`, documented
> in `CONFIGURATION.md` and `moonlight.conf.example`. Applied on the server so hidden requests
> never reach the browser: `ActionOutcome::shown` / `ConsoleReply::shown` (`model.rs`, tested in
> `request_tests`) in `run_action`, `run_instance_log`, `run_instance_console`,
> `run_stack_validate` and `run_stack_preview` (`api.rs`); settings test for the default and the
> parse. AGENTS.md's write recipe now says the dry-run preview needs the setting on.
> Browser: the list style checked on the page (no markers, no indent). Not seen end to end:
> writes are on in the dev config, so a result dialog needs a real write; the next write shows
> it.

**Goal.** After an action runs (create, edit, delete…) the result dialog lists the REST requests
it sent as a numbered list (`1.`, `2.`…), which reads like steps. Keep each request's method badge
(`POST`, `PATCH`, `DELETE`), path, service and body, but drop the numbers. Then make the list
optional: a new `[ui] show_requests` setting, **off by default** (users see only *Done* or the
errors, like Horizon's success message), **on** in the repo's `moonlight.conf` (the
development cloud, where the requests are what is being checked).

**Implementation.**

- Numbers: `RequestList` (`components/dialog.rs`) renders `<ol class="requests">`; the CSS
  (`style/main.css`, `.requests { … padding-left: 20px; … }`) keeps the markers. Use
  `list-style: none; padding-left: 0` (or a `<ul class="plain">`). Same component in the instance
  *Log*/*Console* tabs (`pages/instance_detail.rs`) and *Preview Stack* (`pages/stack_launch.rs`).
- Setting, server-side like `[ui] show_error_details` (`server/config.rs`, `server/errors.rs`),
  so hidden requests never reach the browser: `run_action` (`api.rs`) clears
  `ActionOutcome.requests` when the setting is off and `mode = on`; same for `ConsoleReply`
  (`run_instance_log`, `run_instance_console`, `run_stack_validate`, `run_stack_preview`). Add it
  to `server/settings.rs` (`[ui]`, env `MOONLIGHT_SHOW_REQUESTS`), `server/config.rs`,
  `CONFIGURATION.md` (Moonlight-only setting, no Horizon equivalent), `moonlight.conf.example`
  (`show_requests = false`) and the repo's `moonlight.conf` (`show_requests = true`).
- **Dry-run always shows them** (the preview is all dry-run produces, and AGENTS.md's recipes
  verify writes by reading it); the setting only applies to requests really sent. Say so in
  `CONFIGURATION.md`.
- Tests: settings parse and default (`false`); a pure helper deciding whether to keep the
  requests (`mode`, setting) used by every server fn above; `Outcome` shows no empty list.
- Verify in the browser in dry-run (list without numbers) and with the setting off and on.

**Open question for the user.** Whether dry-run should ignore the setting as proposed.

## 79. Alarming (Aodh): alarms list, detail, history, create/edit/delete

> 🔗 **Issue:** [#9]
>
> ✅ **Done (2026-12-10).** Reopened by the user after the 2026-11-03 postponement; slices 2
> and 4 finished it. **Slice 2:** `OsAction::AlarmSetEnabled { id, enabled, spec }` → `PUT
> v2/alarms/{id}` with the whole alarm and `enabled` set (Aodh has no PATCH; `alarm_update`
> builds it), `AlarmSetState { id, state }` → `PUT v2/alarms/{id}/state` with the bare JSON
> string, checked against `model::ALARM_STATES`, and `AlarmDelete { id }` → `DELETE
> v2/alarms/{id}` (`server/actions/alarm.rs`, all in `OsAction::plugins` as `Alarming`).
> `ops::alarm_items` (row menu and detail header): *Edit Alarm*, *Enable*/*Disable Alarm*
> (`Dialog::simple`), *Set Alarm State* (a select that starts on another state than the
> current one, an intro saying Aodh calls the new state's actions and re-evaluates) and
> *Delete Alarm* (`Dialog::confirm`, last, red). Edit and Enable/Disable are offered only for
> `ALARM_TYPES`: `AlarmSpec::body` can't rebuild a `composite` or other alarm for the PUT. The
> list has row selection and the bulk *Delete Alarms* (`ops::bulk_delete`); deleting from the
> alarm's page goes back to the list (`leave::Removal`). **Slice 4:**
> `mapping::heat::resource_href` links every `OS::Aodh::*` resource of a stack to
> `/project/alarms/{physical_id}`. Tests: dry-run bodies of the three actions and the refused
> state and empty ID (`actions/alarm.rs`), the menu per type, enabled flag and state
> (`ops/alarms.rs`), the Heat link (`mapping/heat.rs`). Both clippy runs and both `cargo doc`
> runs clean, `cargo nextest run --features ssr` 722/722 passed. Checked in the browser on
> ttcp-dev (Spanish), nothing submitted: the menus of both alarms (*Habilitar alarma* on the
> disabled one), the *Set State* and *Delete* dialogs, and the bulk delete of two alarms with
> its "I understand" box. **Not checked:** the detail page's menu (same `alarm_items`), the
> Heat link (no stack with an Aodh resource), and a real send of the three writes. Still open
> from the notes below: the transient "Service not available" after a create and the generic
> error text of a refused write.
>
> **Time constraints and the wizard (2026-12-10, the user's follow-up).** Layout approved by the
> user on a clickable Mística mockup, `new-branding/mockup/alarm-wizard.html` (git-ignored; copy
> it to `target/site/mockup/` to view it on the dev server). *Create/Edit Alarm* is now a
> four-step wizard (`ops::alarm_dialog`): *Alarm* (*Enabled* switch, name and description at one
> width, severity as chips coloured like the list's pills: `RadioStyle::Tones`), *Condition*
> (the type as selectable cards with a line each, only on create; then its fields: long text
> with its title and (i) above the box, short fields as floating boxes with the (i) beside
> them; aggregation, comparison, threshold and granularity each have one, comparison's is the
> new `K::TipComparison`; evaluation periods is a counter), *Actions* and *Schedule*. The
> schedule edits Aodh's `time_constraints` (`Kind::TimeWindows`, `components/time_windows.rs`):
> one card per window with name, time zone (suggestions, UTC when empty), day chips with
> *Every day / Weekdays / Weekend*, *From* and *Until* time pickers (an end before the start
> runs past midnight), or with *Custom cron* a raw start and a duration in minutes; a summary
> line and the exact start and seconds sent. Pure logic in `model/alarm_schedule.rs`:
> `WindowRow` (`from_constraint` opens `M H * * <days>` windows of up to a day as chips, the
> rest as custom cron, unchanged; `constraint` builds Aodh's form), `cron_days` (Monday-first
> chips to Sunday-first cron ranges), `check_time_constraints` (names present and unique, five
> or six cron fields, duration above 0, a zone-like name), also run by `AlarmSpec::body` on the
> server. Tests: the cron mapping both ways, opening and checking rows, the summaries, the
> wizard's steps and the windows reaching `AlarmCreate`. `TimePicker` gained `now = false`.
> Both clippy runs clean, 730/730 tests passed. Checked in the browser (dialogs opened, never
> submitted): all four steps on create, *Edit Alarm* on an event alarm (type fixed, only its
> fields), two windows (chips and custom cron), English dark and Spanish light. Fixes from that
> pass: shorter type card names (*Gnocchi: one resource / metrics / resources*), the five type
> cards three across, and *Granularity* without "(s)" since the box has an `s` suffix.
> **Offered types (same day, the user's follow-up: the test cloud runs only Prometheus and event
> alarms).** `[alarming] types` in `moonlight.conf` (env `MOONLIGHT_ALARM_TYPES`; all when unset,
> unknown names stop start-up) reaches the client as `Capabilities::alarm_types`;
> `Capabilities::alarm_types()` also drops the Gnocchi types unless the catalog has `metric`
> (fail open when detection failed), so they appear by themselves once Gnocchi is deployed and
> listed. *Create Alarm* shows only those cards and starts on the first; `api::apply` refuses an
> `AlarmCreate` of an unlisted type. Edit, state and delete are unaffected. Tests: the capability
> rule, the settings parsing and the dialog's cards.
> **CLI equivalent (same day, the user's follow-up).** `model/cli.rs` now gives
> `python-aodhclient` commands: `openstack alarm create` with each type's own options (event
> filters as `field<op>value;…`, time windows as `--time-constraint 'name=…;start=…;duration=…'`,
> no comparison or threshold for an event alarm), `alarm update --enabled`, `alarm state set` and
> `alarm delete` (one per alarm: the client takes a single ID). Edit has none: aodhclient's update
> merges, so the full replacement doesn't map to one command. Unit-tested (create for
> Prometheus, event and Gnocchi, plus the three small ones); shown only in the result dialog
> after a write, so not seen in the browser (nothing was submitted).
>
> 🚧 **In progress (2026-10-30): slice 1 (read-only) built.** The user chose a new *Monitoring*
> group: Project › Monitoring › Alarms (`/project/alarms`, `/project/alarms/:id`). Gating:
> `Plugin::Alarming` (`alarming`), `needs::ALARMING` (plugin and the `alarming` service), the
> group's `requires` in `components/nav.rs`, `plugin_enabled` in `api::list_alarms` /
> `api::get_alarm`. Requests: `JsonRequest::alarming` (`server/actions.rs`, paths prefixed
> `v2/`, no discovery, like Barbican); `fetch::alarms` pages `GET v2/alarms` with
> `q.field=project_id` (admins see every project's), `limit=100` and `marker`;
> `fetch::alarm` gets `v2/alarms/{id}` and `…/history?limit=200` in parallel (history
> soft-fails). Models `AlarmRow`, `AlarmRule` (Gnocchi thresholds in one variant, `Prometheus`,
> `Event`, `Raw` JSON for `composite` and the rest), `AlarmTimeConstraint`, `AlarmChange`,
> `AlarmDetail`; mappers `mapping::alarms` / `alarm_detail`, two tests with Aodh-shaped JSON
> (every rule type, string thresholds, empty names and severities, history order and its JSON
> `detail`), plus a nav test. Page `pages/alarms.rs`: list (Name, Type, State pill, Severity
> pill, Enabled, one-line Condition such as `mean(cpu) > 80 · instance <id>`, State since),
> detail with *Overview* (Information, Rule per type with a link to the instance for Gnocchi
> `instance` resources, Actions on state change, Time constraints) and *History*. i18n in both
> languages; `[plugins] enabled` documents `alarming` (CONFIGURATION.md,
> `moonlight.conf.example`), and the repo-local `moonlight.conf` (ttcp-dev) enables it.
> Results: both clippy runs clean, `cargo nextest run --features ssr` 387/387 passed.
> **Not verified in the browser** (the extension was not connected): check on ttcp-dev that
> Aodh's catalog URL is unversioned (else drop the `v2/` prefix), that the `project_id` query
> and `marker` paging are accepted, and which alarm types the cloud uses. Left: slices 2
> (delete, enable/disable, set state), 3 (create/edit) and 4 (Heat `OS::Aodh::*` links).
>
> **Slice 3 built (2026-10-30), before slice 2 as the user asked:** *Create Alarm* (list header)
> and *Edit Alarm* (row menu and detail page), `ops::alarm_dialog`, for the types the user
> chose: `prometheus`, `gnocchi_resources_threshold`, both Gnocchi aggregation types and
> `event` (`model::ALARM_TYPES`). The fields follow the type (`show_if`/`when`); on edit the
> type is fixed and only its fields show. `OsAction::AlarmCreate(AlarmSpec)` → `POST
> v2/alarms`, `AlarmUpdate { id, spec }` → `PUT v2/alarms/{id}` with the whole alarm (Aodh
> replaces it), so `AlarmRow::spec` (mapped from the list's full alarms, `mapping::alarm_spec`)
> carries what the form doesn't edit: the time constraints. `AlarmSpec::body` builds and
> checks the body in the dialog and on the server: name, type, severity, operator, a finite
> threshold, Gnocchi granularity and periods above 0, the Gnocchi search as valid JSON (sent
> as text, as Aodh stores it), event filters `field op value` (symbols or Aodh names, the
> format the detail page shows), action URLs with Aodh's notifier schemes (`http(s)`,
> `trust+http(s)`, `log`, `zaqar`, `trust+zaqar`). Thresholds accept a decimal comma. Every
> field has a help text in both languages (guarded by the dialog test). The complex fields
> (type, PromQL, metric, metric IDs, resource type and ID, Gnocchi search, aggregation,
> threshold, granularity, evaluation periods, event type and filters, alarm actions) also have
> an (i) tooltip with metric names, units and examples: `Field::tip`, rendered by
> `widgets::InfoTip`, whose text takes lines, list items (a leading dash) and inline bold,
> italic and code (`widgets::tip_inline`; tests guard the parsing and that no tip leaves its
> markup unpaired). Tests: dry-run bodies of every type and the refusals (`actions.rs`), the
> dialog (`ops.rs`), the spec round trip of an unchanged alarm (`mapping.rs`). Both clippy runs
> clean, 392/392 tests passed.
>
> **Verified on ttcp-dev (2026-10-30).** Aodh's catalog URL is unversioned (the `v2/` prefix is
> right), the `project_id` query works, and the cloud has no Gnocchi (`metric`), so its alarms
> are `prometheus`. At the user's request one alarm was created from the dialog:
> `whismur-cpu-high` (`c49714af-…`), query
> `rate(ceilometer_cpu{resource="<whismur's ID>"}[5m]) / 10000000` > 80, moderate, no actions;
> list, detail and history show it (*Insufficient data* until Aodh evaluates it; whether the
> `ceilometer_cpu` name exists in this Prometheus is still to be seen when the user loads the
> instance). Two bugs found and fixed: Aodh's create returns `alarm_id`, so `Exec::create`
> reported a created alarm as a failure (`actions::created_id`, tested); and Aodh refuses
> `log://` actions to non-admins with a **401**, which `errors::classify` took for an expired
> session and signed the user out (a 401 saying "not authorized to" is now `Forbidden`,
> tested). The tooltip and help say `log://` is for admins only. 394/394 tests passed.
> Still open: the transient "Service not available" seen once on the detail page right after
> creating; the error text of a refused write is generic unless `[ui] show_error_details`.
>
> **Confirmed by the user (2026-10-28):** ttcp-dev has Aodh in the catalog, its endpoint is
> reachable and alarms can be created there, so slices can be verified on it (writes only when
> the user says so). Still open: the alarm types the cloud uses (the panel's place was settled on 2026-10-30).

**Goal.** Manage the project's Aodh alarms from Moonlight, for clouds that run Aodh (`alarming`
in the catalog): see which alarms exist and their state (`ok`, `alarm`, `insufficient data`),
what they watch, their history, and create, edit, enable/disable, reset the state of and delete
them. Upstream Horizon has no maintained Alarming panel (the old *Telemetry* one was removed), so
there is no Horizon layout to copy; the production Horizon of item 5's review has no such group
either (check). Alarms also appear in Heat templates (`OS::Aodh::*` resources, roadmap 62), whose
*Resources* tab could then link to them.

What the user gets:

- *Alarms* list (new *Monitoring* group, or under *Project › Compute*; **open question**): Name
  (linked), Type, State (pill: `alarm` red, `ok` green, `insufficient data` grey), Severity
  (`low`, `moderate`, `critical`), Enabled, what it watches (resource or query, short), Actions.
- Detail: overview (rule shown per type: metric, aggregation, comparison, threshold, granularity,
  evaluation periods; or the PromQL query and threshold for `prometheus` alarms), actions
  (`alarm_actions`, `ok_actions`, `insufficient_data_actions` URLs: webhooks, Heat scaling
  signals, Zaqar), repeat actions, time constraints, and a *History* tab (state changes and rule
  changes, newest first).
- Actions: *Create Alarm* and *Edit Alarm* (form per type, see below), *Enable*/*Disable*,
  *Set State* (Aodh's `PUT …/state`, mostly for testing a webhook), *Delete Alarm* (destructive
  dialog, bulk delete on the list).

**Implementation.**

- Gating like Heat (roadmap 62): `model::Plugin::Alarming` (`name()` `alarming`, also the
  catalog type), `needs::ALARMING = All[Plugin(Alarming), Service("alarming")]`, the group's or
  panel's `requires` in `components/nav.rs`, `plugin_enabled(Plugin::Alarming)?` in every server
  fn, the actions in `OsAction::plugins`. Off by default (`[plugins] enabled`).
- No Aodh API in the SDK: `JsonRequest::alarming` like `orchestration`/`key_manager`
  (`server/actions.rs`). **Check** what Aodh's catalog URL looks like on the cloud (versioned or
  not; paths are `v2/alarms…`).
- Reads (`fetch.rs`, GET only): `GET v2/alarms` (Aodh filters by query; the project's by default,
  but admins may see more: filter by `project_id`, like Neutron in AGENTS.md §6),
  `GET v2/alarms/{id}`, `GET v2/alarms/{id}/history` (paged with `limit`/`marker`, newest first),
  `GET v2/alarms/{id}/state`. Models `AlarmRow`, `AlarmDetail` (rule as an enum per type),
  `AlarmChange`; pure mappers tested with Aodh-shaped JSON, unknown types shown as raw JSON.
- Writes (`OsAction`, dry-run tests asserting each body): `AlarmCreate(AlarmSpec)` → `POST
  v2/alarms`; `AlarmUpdate { id, spec }` → `PUT v2/alarms/{id}` (Aodh replaces the alarm:
  send the whole spec); `AlarmSetEnabled { id, enabled }` (the same PUT with `enabled`);
  `AlarmSetState { id, state }` → `PUT v2/alarms/{id}/state` with the bare JSON string;
  `AlarmDelete { id }` → `DELETE v2/alarms/{id}`. Action URLs (`http(s)://`, `trust+http(s)://`,
  `log://`, `zaqar://`) checked server-side.
- Types: start with the ones the cloud runs. **Open question, check on ttcp-dev:** RHOSO's
  telemetry is Prometheus-based (`prometheus` alarms with a PromQL `query`), older clouds use
  Gnocchi (`gnocchi_resources_threshold`, `gnocchi_aggregation_by_*_threshold`); `event`,
  `composite` and `loadbalancer_member_health` exist too. The form needs one set of fields per
  type (`Field::…when("type", …)`); list and detail can show every type from the start.
- Slices, in order: (1) list and detail with history (read-only); (2) delete, enable/disable,
  set state; (3) create/edit for the cloud's type(s); (4) links from Heat's `OS::Aodh::*`
  resources (`mapping::resource_href`).
- i18n for every label, state and severity, both languages. Verify on ttcp-dev in dry-run.

**Open questions for the user.** Where the panel goes (a new *Monitoring* group or under
*Compute*). Which alarm types matter (depends on the cloud's telemetry). Whether ttcp-dev and the
production cloud have Aodh at all: answered for ttcp-dev (yes, see the note above); the
production cloud is unknown.

## 80. 🔒 WebSSO sign-in (OIDC/SAML via Keystone)

> ✅ **Done.** Slices 1 to 4 done (2026-10-29/30), checked end to
> end on ttcp-dev with `tef-adfs` (OIDC, ADFS): sign-in, logout to ADFS's
> `/adfs/oauth2/logout`, and a new sign-in that asked for the password again. Settings: `[websso] enabled`,
> `choices` (`{ id, label }`), `initial_choice`, `idp_mapping` (`id → { idp, protocol }`),
> `keystone_url` (Horizon's `WEBSSO_KEYSTONE_URL`, default `[keystone] url`, `/v3` optional)
> and `logout_url`, validated by `settings::websso` into `Config::websso`
> (`server/websso.rs::WebSso`) and `LoginPrefs::{websso_choices, websso_initial}`. Enabled
> needs `[session] public_url`; IDs are `[A-Za-z0-9._-]`, unique, at least one besides
> `credentials`; mapping keys must be federated choices. Documented in `CONFIGURATION.md`
> (*WebSSO*) and `moonlight.conf.example` (off). The login page shows *Authenticate using*
> when there are two or more choices (no `name`, so `login` never gets it); a federated
> choice hides domain, user and password (`.login-fields`, `display: contents`) and the
> button becomes a link (`rel="external"`, or the router catches it and shows its 404) to
> `GET /auth/websso/start?choice=…` (`prefs::WEBSSO_START`, axum route in `main.rs`). That
> route sets the nonce cookie and answers `303` to `WebSso::start_url` (both Keystone URL
> shapes, IdP/protocol segments percent-encoded, `origin` = public origin + `/auth/websso`,
> query-escaped); `400` for any other choice, `404` with WebSSO off.
>
> Callback (slice 3, login-CSRF guard chosen by the user: nonce cookie). `start` sets
> `__Host-ml_sso` (`HttpOnly; Secure; SameSite=None; Path=/; Max-Age=600`), a private
> (AES-GCM) cookie holding only its expiry; `POST /auth/websso` (`websso::callback`, the only
> path `same_origin_only` lets through, via `websso::is_callback`, and only with WebSSO on)
> needs that cookie valid and unexpired, not yet used (`AppState::websso_used`, keyed by
> hash of the cookie value, atomic `get_with`; per process), and `Origin` absent, `null` or
> Keystone's (`origin_allowed`). Then `os::login_with_token` (`v3token`, unscoped: validates
> the token and returns a new unscoped one) and `os::new_session` (factored out of
> `api::login`); the session is refused if its cookie would pass 4096 bytes
> (`session::fits_in_a_cookie`: federated tokens can carry IdP groups; 940 bytes seen).
> The callback sets the session cookie in its answer to Keystone's POST and `303`s to
> `/project` (`websso::signed_in`), as Horizon does; the browser keeps that `SameSite=Lax`
> cookie. Pitfall found on ttcp-dev: axum's `[(SET_COOKIE, a), (SET_COOKIE, b)]` *inserts*,
> so the nonce removal replaced the session cookie; `signed_in` uses `AppendHeaders` (test
> `signing_in_sets_the_session_cookie_and_deletes_the_nonce`). A same-site hop page tried
> before finding that was removed again. `start` logs `websso start` with the choice. Refusals go to
> `/login?sso=expired|failed|noprojects` (`Refusal::code`), shown by the login page
> (`K::SsoNotStarted`, `LoginFailed`, `NoProjects`). The session's domain is the token
> user's domain name, else `Federated`. Logged as `login` with `method = "websso"`, never the
> token. `session::require` now logs why a page load went to the login page (no cookie,
> doesn't decrypt, logged out, expired). Tests in `server/websso.rs` and `server/session.rs`.
>
> Slice 4. `Session::websso: Option<SsoVia { identity_provider, protocol }>` (serde default
> `None`) marks WebSSO sessions; the choice travels in the nonce (`Nonce::choice`) and
> `WebSso::via` turns it into the provider (only with `idp_mapping`) and protocol. Domain: the
> token's user domain name, else its ID (`os::login_result`), which is what the Identity panels
> pair with `users/{me}`'s `domain_id`; the login form's domain logic never reads the
> session. API Access (user's choice): a WebSSO session gets a `v3websso` `clouds.yaml`
> (`downloads::WEBSSO_CLOUDS_YAML`, `templates/websso_clouds.yaml.j2`, after the user's
> ttcp-dev example; `[api_access] websso_clouds_yaml_template`; template variables
> `identity_provider`, `protocol`) and a note that `openrc` needs a Keystone password, linking
> to application credentials (`Credentials::federated`, `K::FederatedApiAccessNote`). Logout:
> `api::logout` revokes as before, then redirects WebSSO sessions to `[websso] logout_url`
> when set (Leptos follows an off-site server-function redirect with `set_href`), since
> Moonlight can't delete the IdP's cookies. Documented with the `mod_auth_openidc`
> `?logout=` form; on ttcp-dev ADFS's own logout URL was enough.
>
> API Access checked in the browser by the user. Item 77 (discarded) has the note on why keep-alive
> can't renew WebSSO sessions. Login page polish (user's request): *Authenticate using* and the
> `[login] domain_choices` dropdown use the themed `Combo` (`components/select.rs`; the domain
> one with a hidden `domain` input), labels from `pages::login::sso_label` (tested), and the
> "PoC is read-only" footer is gone (`K::ReadOnlyHint` stays as the header badge's tooltip).
> Slice 5 dropped by the user. Nothing left. Slice 5 (Identity › Federation panels) was
> dropped by the user (2026-10-29): Moonlight will not have them.

**Goal.** Let users of a federated cloud sign in through their identity provider (Keycloak,
Azure AD, ADFS…) instead of a Keystone password, as Horizon does with `WEBSSO_ENABLED`. Horizon's
behaviour:

- The login form gets an *Authenticate using* select (`WEBSSO_CHOICES`, e.g. *Keystone
  Credentials*, *OpenID Connect*, *Security Assertion Markup Language*), preselected with
  `WEBSSO_INITIAL_CHOICE`. Credentials keep today's form; any other choice hides username and
  password and sends the browser to Keystone.
- The redirect is `{keystone}/v3/auth/OS-FEDERATION/websso/{protocol}?origin={dashboard}/auth/websso/`,
  or, when `WEBSSO_IDP_MAPPING` maps the choice to an `(idp, protocol)` pair,
  `…/OS-FEDERATION/identity_providers/{idp}/protocols/{protocol}/websso?origin=…`. Keystone's
  Apache (`mod_auth_openidc`, `mod_shib`) does the IdP dance; Keystone then answers with an
  auto-submitting HTML form that **POSTs** `token=<unscoped token>` to `origin`, which must be
  listed in Keystone's `[federation] trusted_dashboard`.
- Horizon validates that token (`GET /v3/auth/tokens`, `X-Subject-Token`), lists
  `GET /v3/auth/projects` and continues as after a password sign-in. Logout revokes the token;
  `WEBSSO_DEFAULT_REDIRECT_LOGOUT` can also send the browser to the IdP's logout URL.
- Horizon also has Identity › Federation (identity providers, mappings, protocols) for admins.
  **Out of scope** by the user's decision (2026-10-29): Moonlight will not have those panels;
  federation is configured in Keystone directly.

**Implementation**, in slices:

1. **Settings.** `[websso] enabled` (default `false`), `choices` (list of `{ id, label }`, the
   first being `credentials`), `initial_choice`, `idp_mapping` (`id → { idp, protocol }`),
   `logout_url`. `[session] public_url` (item 48) becomes required when enabled: it builds
   `origin` and must equal Keystone's `trusted_dashboard` byte for byte. Validated in
   `server/settings.rs::config` into `config::Config`, documented in `CONFIGURATION.md` and
   `moonlight.conf.example`, sent to the login page with `LoginPrefs`.
2. **Login page** (`pages/login.rs`): the *Authenticate using* select (i18n both languages);
   for a WebSSO choice, a plain link or GET navigation to a new axum route
   `GET /auth/websso/start?choice=…` that answers `302` to the Keystone URL above (built and
   escaped on the server from the settings, never from the browser's input beyond the choice ID).
3. **Callback.** Axum route `POST /auth/websso` (in `main.rs`, next to `leptos_routes`) reading
   the form field `token`. It is a **cross-site** POST from Keystone's origin, so
   `server::same_origin_only` must let exactly this path through; that makes it a login-CSRF
   target (an attacker posts their own token). **Open question:** the guard. Keystone checks
   `origin` by exact string, so a nonce in the URL breaks it; a short-lived `__Host-ml_sso`
   nonce cookie set by `/auth/websso/start` must be `SameSite=None; Secure` to come back on that
   cross-site POST. Accept only with that cookie (and `Origin` = the Keystone host), then delete
   it. Then: validate the token with `v3token` (`os::connect`, `auth_cache: Some(false)`, as in
   `os::projects`), list projects with `list_projects_with`, build the `Session` as `api::login`
   does (factor the shared part out), `session::store`, `303` to `/`. Log `login` with
   `method = "websso"`. Never log the token (§1.5). The throttle (item 50) does not apply: no
   password reaches Moonlight.
4. **Session details.** Federated users have no `password_expires_at`; `user.domain` comes from
   the token (`Federated` in Keystone's response); `domain` in the `Session` must not break the
   username-domain logic of the login form or Identity. Logout: revoke as today
   (`actions::revoke_token`), then redirect to `[websso] logout_url` when set. Item 77's renewal
   by cached password can't work here: such sessions end with the token (say so in item 77).
5. ~~**Federation panels**~~: dropped (see the goal); do not add them.

**Tests.** Settings: defaults, a full `[websso]` section, `enabled` without `public_url`
refused. The start URL for both URL shapes, with escaping. The callback guard: missing,
wrong or reused nonce refused, `same_origin_only` still refusing every other cross-site POST.
Session building from a federated token JSON (mapping test).

**Open questions** (settled). The login-CSRF guard: the nonce cookie. Test cloud: ttcp-dev
federates with ADFS (`tef-adfs`), enough to verify slices 2 to 4. `WEBSSO_KEYSTONE_URL`:
supported as `[websso] keystone_url`.

## 81. Write the server log to a file (`[log] file`, rotation)

> ✅ **Done.** `[log] file` (env `MOONLIGHT_LOG_FILE`), `rotation` (`never` | `hourly` |
> `daily`, default `daily`), `keep` (default 7, 0 = all), `stdout` (default `false`) and `format`
> (`text` | `json`) in `settings.rs::Log` (`Rotation`, `LogFormat` enums: an unknown value is
> refused when the file is read). `server/logging.rs::subscriber` builds a registry with the
> `EnvFilter` and boxed `fmt` layers: the file through `tracing-appender`'s `rolling::Builder`
> (prefix = the file name, so `moonlight.log.2026-10-29`; `never` writes `moonlight.log`) behind
> `non_blocking`, without ANSI; stdout when there is no file or `stdout = true`. `main.rs` keeps
> the `WorkerGuard` for the life of `serve`. A missing directory or an unwritable file stops
> start-up with `configuration error: [log] file …` (exit 1); `tracing-appender` would have
> created the directory. Mode `0640`: `tracing-appender` has no mode option, so `logging.rs`
> tightens the process umask (`rustix`, `| 0o027`) before the first file is opened. Decisions on
> the open questions: rotation by `tracing-appender`, with `never` for `logrotate`
> (`copytruncate`, no `SIGHUP` reopen); `format` shipped now (`tracing-subscriber`'s `json`).
> Tests: `settings::the_log_goes_to_stdout_unless_a_file_is_set` (defaults, full section, unknown
> `rotation`/`format`, the variable) and three in `logging.rs` (text file without colours and not
> group-writable or readable by others, dated JSON file, missing directory). Checked with the
> real binary on port 3010 and the repo's `moonlight.conf`: the start-up lines went to
> `moonlight.log.2026-10-29` (`-rw-r-----`) and nothing to stdout. Documented in
> `CONFIGURATION.md` and `moonlight.conf.example`. Not done: graceful shutdown on `SIGTERM`
> (the guard is only dropped when `serve` returns, so a kill can lose the last queued lines).

**Goal.** Today the log only goes to stdout (`tracing_subscriber::fmt()` in `main.rs::serve`),
which suits systemd's journal and containers but not a plain VM or a `nohup` start, where the
sign-in, write and *cross-origin request refused* lines (items 48, 50, 63) are lost unless the
operator redirects them. Horizon logs through Django's `LOGGING` dict, usually to
`/var/log/horizon/horizon.log`. Operators should be able to point Moonlight at a file with one
setting, keep it from growing forever, and still read the console while developing.

**Implementation.**

- Settings in `server/settings.rs::Log`: `file` (path; unset or `""` = stdout only, today's
  behaviour), `rotation` (`never` | `hourly` | `daily`, default `daily`), `keep` (rotated files
  kept, default `7`), `stdout` (also write to stdout when `file` is set, default `false`), and
  `format` (`text` | `json`, `json` for log shippers; `tracing-subscriber`'s `json` feature).
  Env `MOONLIGHT_LOG_FILE` in the `ENV` table. Documented in `CONFIGURATION.md` (core table,
  next to `[log] filter`) and `moonlight.conf.example`.
- `main.rs::serve`: build the subscriber from layers (`tracing_subscriber::registry()` with the
  `EnvFilter`, a file layer and an optional stdout layer) instead of `fmt().init()`. File layer:
  `tracing-appender`'s `rolling::Builder` (`rotation`, `filename_prefix`, `max_log_files`) behind
  `non_blocking`, so a slow disk never stalls a request; keep its `WorkerGuard` alive in
  `serve` so the last lines are flushed on exit. No ANSI colours in the file (`with_ansi(false)`).
- Fail at start-up, before serving, when the directory doesn't exist or isn't writable: print
  `configuration error: [log] file …` to stderr and exit 1, like the other settings. Create the
  file with mode `0640`: it holds usernames and client addresses (never tokens, §1.5).
- Keep the start-up lines (`configuration files, in order: …`) going to the configured outputs:
  logging is set up right after `settings::load`, as today.
- Tests in `settings.rs`: defaults, a full `[log]` section, unknown `rotation`/`format`
  refused, `MOONLIGHT_LOG_FILE`. A unit test for the writer factory (a temp dir gets a file
  after one event and the guard is dropped).

**Open questions.** Rotation by Moonlight (`tracing-appender`, proposed) or by the system's
`logrotate`: the latter needs `copytruncate` or reopening the file on `SIGHUP`, which
`tracing-appender` doesn't do; `rotation = "never"` leaves that path open. Whether the format
setting is wanted now or later.

## 82. Project › Quotas: every quota of the project, with usage, editable with permission

> ✅ **Done** (2026-11-01; started 2026-10-29). **Built:** `/project/quotas` (`pages/quotas.rs`, nav
> between Overview and API Access): a card per service with *Quota*, *Used*, *Reserved* (only when
> non-zero), *Limit* and a bar (70 % / 90 % as the Overview's donuts). `fetch::quotas` reads Nova
> `quota_set::details_20`, Cinder `quota_set::get?usage=true`, Neutron `quota::details` and, with
> the `load-balancer` plugin and Octavia in the catalog, `quota::get` plus `lbaas/quotas/defaults`
> for `null` limits, in parallel, each failing on its own. `mapping::quota_rows` keeps every key
> but Nova's pre-2.36 network proxies and Octavia's deprecated `loadbalancer` / `healthmonitor`
> (`health_monitor` is the current name: ttcp-dev returns only that), editable keys first
> (`QuotaService::keys`), then Cinder's per-type keys grouped by type. Labels in
> `ops::quota_label` (unknown keys show the API name). *Edit Quotas* per card
> (`ops::edit_quotas_dialog`, everyone sees it unless `[ui] quota_edit` says otherwise, item
> 112) sends `OsAction::QuotaUpdate { service, project_id, values }` with only the changed keys
> (`model::quota_changes`, refusing a limit below usage unless `-1`); `actions::quota_update`
> sends a JSON `PUT` (`os-quota-sets/{p}` for Nova and Cinder, `quotas/{p}`,
> `lbaas/quotas/{p}`) and refuses keys outside `keys()`. A 403 shows
> *You have no permission to edit quotas* through the new `Dialog::forbidden`. Identity's
> project page links *Quotas* here. Tests: mapper shapes of the four services, `quota_changes`,
> units, dialog fields and build, labels for every key, bar percentages, the dry-run of each
> service's `PUT`. **Measured on ttcp-dev** (admin2): 4 cards (Compute 10, Volumes 19 with 4
> volume types, Network 10, Load Balancers 7), 5 API calls in 0.25–0.30 s; dialogs open with the
> current limits (unlimited as `-1`); no console errors; only GETs. **Saves tried on ttcp-dev**
> (2026-10-29, admin2 with `power_user` on project *pokemon*, +1 on Instances, Volumes and
> Networks): the three `PUT`s reached the right URLs and all were refused with 403 by each
> service's policy (`os_compute_api:os-quota-sets:update`, `volume_extension:quotas:update`,
> `rule:update_quota`). Each dialog showed *You have no permission to edit quotas*, the limits
> stayed as they were, no console errors. **Barbican** (2026-10-29): with the `key-manager`
> plugin and Barbican in the catalog, a *Key Manager* card (`QuotaService::KeyManager`: secrets,
> containers, orders, consumers, CAs). Barbican reports no usage, so `mapping::key_manager_quota_rows`
> reads `GET v1/quotas` (the token's project, defaults applied) plus the `total` of
> `secrets` / `containers` / `orders?limit=1`, each soft (`-` when one fails); consumers and CAs
> show `-`. Those lists skip secrets whose creator turned project access off (unless shared with
> the user), so a note under the table (`K::KeyManagerUsageNote`) says *Used* covers only what
> the user can see. *Edit Quotas* sends `PUT v1/project-quotas/{p}` `{"project_quotas": {…}}` (Barbican
> updates only the keys sent), in `OsAction::plugins` as `KeyManager`. Tests: the mapper, the
> dry-run, the plugin, labels. Measured on *pokemon*: 5 cards, 9 API calls in 0.53 s; Secrets 2
> and Containers 1 match their panels, all unlimited; dialog opened (not submitted). **Not
> verified:** a successful save (needs a user the policy lets update quotas, e.g. `admin`), on
> any service.
>
> **Modify Quotas from Identity built (2026-11-01; page, as the user chose over a tabbed
> dialog).** With the `admin` role (`needs::ADMIN`), Identity › Projects shows *Modify Quotas*
> after *Edit Project* (Horizon's order) in each row menu and on the project page
> (`ops::identity_project_items(…, admin)`), a link to `/identity/projects/{id}/quotas`
> (`pages/quotas.rs::IdentityProjectQuotasPage`: breadcrumbs Identity › Projects › name ›
> Quotas, the same cards through `QuotaCards`, each *Edit Quotas* for that project). The project
> page's *Quotas* link goes there for another project (admins), to Project › Quotas for the
> current one. Server: `api::list_project_quotas(id)` (`scoped_id`, then `require_admin` before
> any OpenStack call), `fetch::quotas` gains `session_project`, `fetch::project_name` names the
> project (ID on failure), `model::ProjectQuotas`. Barbican for another project:
> `project-quotas/{p}` (404 = nothing set) with no *Used*; keys without their own value use the
> defaults only when the session's project has none of its own (then `v1/quotas` are the
> defaults), else they are left out (`mapping::key_manager_project_rows`; card note
> `K::KeyManagerOtherProjectNote`). Writes: `QuotaUpdate` unchanged; `run_action` requires the
> role when `OsAction::other_projects_quotas` (also inside a batch). Tests: the menu (admins only,
> order, link), `other_projects_quotas`, the Barbican mapper (defaults known, unknown, nothing
> set); both clippy runs clean, 478 tests pass. **Browser** (ttcp-dev, `zc01001` on *pokemon*,
> no `admin`): no *Modify Quotas* in the menu, and the page opened by URL shows *Access denied*.
> As an admin, tested by the user on 2026-11-01: OK.
>
> ✅ **Done** (2026-11-01). DNS and Swift quotas join their panels when those are built.

**Goal.** A *Quotas* panel under Project (after Overview, `/project/quotas`) listing **every**
quota the cloud's services report for the current project, not only the nine of the Overview's
*Limit Summary*: one card per service (Compute, Volume, Network, and Load Balancer with
Octavia), each a table of *Quota*, *Used*, *Reserved* (when the service reports it), *Limit*
(`Unlimited` for `-1`) and a usage bar, with an *Edit Quotas* button that opens a dialog with
one number field per quota and a tab per service. Today *Quotas* on the project page (item 57)
only links to the Overview.

Horizon spreads this over three places: the Overview's charts (read-only, a subset), Identity ›
Projects › *Modify Quotas* (admin, a workflow with Compute / Volume / Network tabs) and Admin ›
Defaults (the default quota class). This panel replaces the first's detail and the second's
form for the current project; the project page's *Quotas* link and its row action point here.
Default quotas stay out of scope (Admin dashboard, *Also pending*).

**Implementation.**

- **Reads**, in parallel in a new `fetch::quotas(os, project_id)`, each service on its own so
  one failing keeps the others (`QuotaSection::error`, as `fetch::overview`):
  - Nova `compute::v2::quota_set::details_20` (`os-quota-sets/{id}/detail`: `in_use`,
    `reserved`, `limit` per key: instances, cores, ram, key_pairs, server_groups,
    server_group_members, metadata_items, injected_files…; drop `id`, and the keys removed from
    2.36 on, floating_ips, fixed_ips, security_groups, security_group_rules, networks).
  - Cinder `block_storage::v3::quota_set::get` with `usage=true` (volumes, snapshots,
    gigabytes, backups, backup_gigabytes, groups, per_volume_gigabytes, **plus the per-type
    keys** `volumes_<type>`, `gigabytes_<type>`, `snapshots_<type>`, shown grouped under their
    volume type).
  - Neutron `network::v2::quota::details` (already used): every resource it returns, including
    subnet, subnetpool, rbac_policy, trunk with the extension.
  - Octavia `load_balancer::v2::quota::get` when `Plugin::LoadBalancer` is enabled and the
    service is in the catalog (load_balancer, listener, member, pool, health_monitor,
    l7policy, l7rule); usage isn't reported, so *Used* is `-`.
  - Barbican (`key-manager` plugin): done, see the note above. Open: DNS (`dns::v2::quota`) and
    Swift when their panels arrive.
- **Model.** Keep `Quota`/`QuotaSection`, but the Overview's closed `QuotaKey` can't hold
  per-type keys: add a `QuotaRow { service, key: String, used, reserved, limit, unit }` with
  the API's key, a label lookup in `i18n.rs` for known keys (both languages; unknown keys
  shown as the API key, so a new service release doesn't break the page) and units (`ram` MiB,
  `gigabytes*` GiB). Mappers in `server/mapping.rs` with API-shaped JSON tests (`-1`,
  missing `reserved`, per-type keys, Nova 2.36 drops).
- **Page** `pages/quotas.rs`: `Resource` in a `<Transition>`, a `Card` per service with a
  `DataTable`; route in `app.rs`, menu entry in `components/nav.rs` (Project group). Usage bars
  reuse the Overview's `overview::ratio` and `fmt_amount`; 100 % and over shown as Horizon's
  red.
- **Writes**, for admins or whoever the cloud's policy lets update quotas on the project. That
  can't be known beforehand yet (item 35), so the button shows for everyone and nothing is gated
  on `api::is_admin`; a refusal (403, `ErrorKind::Forbidden`) is shown in the dialog as a
  specific error, *You have no permission to edit quotas* (new i18n key, both languages),
  instead of the generic `ErrForbiddenText`, which speaks of *seeing*. When item 35 lands, the
  button follows the policy check instead.
  `OsAction::ComputeQuotaSet { project_id, values }` (`quota_set::set_257` when the cloud's
  compute microversion allows, else `set_236`/`set_20`; a `needs::` entry),
  `VolumeQuotaSet` (`quota_set::set`), `NetworkQuotaSet` (`network::v2::quota::set`) and
  `LoadBalancerQuotaSet` (`load_balancer::v2::quota::set`, in `OsAction::plugins`). `values`
  sends **only the changed keys** (as `model::assignment_changes` does for roles), and
  validation refuses a limit below *Used* unless it is `-1` (Horizon's check; Nova refuses it
  anyway). One dialog submits the services that changed as a batch of actions. Dry-run tests in
  `actions.rs` asserting the method, path and exact body of each (`every_action_has_a_dry_run_test`;
  `project_id` goes through `check_ids`).
- Identity: the project page's *Quotas* link and a *Modify Quotas* row action on Identity ›
  Projects open this panel's dialog for **that** project: the server fns take an optional
  `project_id` (default the session's), so admins can edit another project's quotas as in
  Horizon; the same permission error applies. Details in *Modify Quotas from Identity* below.

**Decided** (2026-10-29): editable by admins or whoever has enough permission on the project;
no gating before item 35, just the permission error on a refused attempt. Everyone sees the
panel, since it is the only place listing every limit.

**Modify Quotas from Identity** (requested 2026-10-31; it belongs to this item, decided then).
With the `admin` role, Identity › Projects shows *Modify Quotas* in each project's row menu and
on its detail page, next to *Manage Members*, *Modify Groups* and *Edit Project*
(`ops::identity_project_items`, `src/components/ops.rs`), so an admin edits **any** project's
quotas, not only the session's. Without the role the item is hidden (`needs::ADMIN`, as the
Admin dashboard), and the server refuses anyway.

- **Server:** `api::list_quotas` (today `fetch::quotas(&c, &s.project_id, …)`) gains an
  optional `project_id`; another project than the session's needs `require_admin` first (as
  roadmap 85's server fns) and goes through `check_id`. `fetch::quotas` already takes the
  project. Barbican's `v1/quotas` reads only the token's project: for another one read
  `project-quotas/{p}` (no usage there; *Used* stays `-`). The writes need no change:
  `OsAction::QuotaUpdate` already carries `project_id`; keep it out of `admin_only` (the
  session's own project stays editable by whoever the policy allows) but have `run_action`
  require the role when `project_id` is not the session's.
- **UI:** the dialog needs the project's current limits and usage, which a menu item can't load
  before opening. Proposed: *Modify Quotas* navigates to `/identity/projects/{id}/quotas`, the
  same `pages/quotas.rs` page (cards, bars, each card's *Edit Quotas*) for that project, with
  the project's name in the header and breadcrumbs (Identity › Projects › name › Quotas); the
  project page's *Quotas* link goes there too for other projects. Alternative closer to
  Horizon: one dialog with a tab per service that loads the cards when it opens (needs a
  dialog that fetches before showing its fields; the engine only loads choice sets today).
- **Tests:** the menu shows *Modify Quotas* only with the role; the server fn refuses another
  project without it (before any call); the Barbican path for another project; dry-run of a
  `QuotaUpdate` for another project (unchanged request). Browser on ttcp-dev with `admin2`:
  another project's page shows its limits, dialogs open (not submitted).

**Open question.** Page (proposed) or tabbed dialog for *Modify Quotas*.

## 83. WebSSO sessions are slower (≈0.5 s → 1.2 s): measure where the time goes, fix Moonlight's part

> ✅ **Done** (2026-10-30): measured; the extra time is not Moonlight's, nothing to fix there.
> Instrumentation kept, at debug level: `api::scoped` logs each server function's `connect_ms`
> (session + connection), `body_ms` and request count (`fetch::serving_counted`), with `user`
> and `websso`; `os::scoped_to` logs connection cache hits and, on a miss, `rescope_ms`,
> `discovery_ms` and whether it was cached. The SDK's own `http_request` events
> (`openstack_sdk::openstack_async=info`) give each request's URL and duration; its token
> header is marked sensitive and bodies are only logged at TRACE (no token found in the log).
> Measured on ttcp-dev, same project, `admin2` (password) vs `zc01001` (WebSSO, `tef-adfs`),
> with `RUST_LOG="moonlight=debug,openstack_sdk::openstack_async=info,warn"`: both hit the
> connection cache (`connect_ms` 0–2) and make the same requests (Instances 1, Overview 3).
> Requests **without** a token (version documents of Keystone, Nova, Neutron, Glance) take
> 35–59 ms for both; every request **with** the token is ≈0.4–0.6 s slower for the WebSSO user
> (Cinder `/v3/` 156 → 714 ms, Neutron `/v2.0/extensions` 110 → 590, Glance `/v2/images`
> 139–171 → 639–854, Nova `flavors/detail` 201 → 675, `servers/detail` 595–837 → 1140–1701;
> Keystone rescope 172 → 234–586). The cost is in the services' token validation
> (keystonemiddleware asking Keystone, which for a federated user resolves roles through its
> IdP groups) and it repeats on every call, so the services don't seem to cache validations.
> For the operators: check `[keystone_authtoken] memcached_servers` / `token_cache_time` in
> Nova, Cinder, Glance and Neutron, and Keystone's own caching (`[cache]`, `[identity]` and
> `[assignment]` caching) for federated users. Not proven: whether it is federation or this
> user (many groups or role assignments); a federated user with few groups would tell. The
> user's view (2026-10-30): Keystone's token caching. To confirm without Moonlight, time
> `GET /v3/auth/tokens` (`X-Auth-Token` and `X-Subject-Token` = the same token) a few times per
> user: a WebSSO token that stays slow on every repeat means Keystone doesn't cache
> validations (`[cache] enabled` with memcached, `[token] caching`, `cache_on_issue`).

**Goal.** The user measured (2026-10-30, ttcp-dev, `tef-adfs`) that requests which take about
0.5 s for a password user take about 1.2 s for a user who signed in through WebSSO (item 80).
Find out where the extra 0.7 s goes, with numbers, and remove whatever part of it is Moonlight's.
If it is Keystone's or the services', say so with measurements and the Keystone or
keystonemiddleware setting that would help, since Moonlight can't change it.

What is known (from the code, 2026-10-30): both kinds of session take the same path after
sign-in. `os::scoped_to` rescopes the session's unscoped token (`v3token` + project) once per
token, project and region and caches the connection in `AppState::connections` (15 min idle),
but only if `os::discover` reaches every service; `AppState::projects` and `capabilities` are
keyed the same way. The only WebSSO differences are the token itself (a federated token,
re-issued by `os::login_with_token`) and the user's roles, which come from IdP groups through
the mapping. That day's log had no `discovery of … failed` lines, so a connection that is never
cached is not proven.

**Implementation**, measure first:

1. **Numbers.** Same project and region, one password session and one WebSSO session (the user
   signs in; never type credentials): compare the `.timing` of Overview, Instances, Networks and
   Volumes (milliseconds and call count from `fetch::timed`), first load and reload. Equal call
   counts with a higher time point at the services or Keystone; more calls point at Moonlight.
2. **Where.** Debug-level timing (no tokens in it, AGENTS.md §1.5): in `os::scoped_to`, cache
   hit or miss and how long the rescope and `discover` took; per request in `fetch::counted`,
   the service and duration. Enable with `[log] filter = "moonlight=debug,…"`.
3. **Likely causes and what to do:**
   - *Connection cache misses* (Moonlight's): a federated scoped token whose catalog makes
     `discover` fail for one service, so every request rescopes and rediscovers. A rescope plus
     discovery costs several round trips, which would fit 0.7 s. Fix: cache the connection
     anyway with a shorter TTL, or rediscover only the missing service.
   - *Token validation in the services* (not Moonlight's): each service's keystonemiddleware
     validates the token against Keystone; for federated tokens Keystone recomputes the
     group-based roles. Without the services' token cache (`[keystone_authtoken]
     memcached_servers`, `token_cache_time`) every call pays it. Report with the numbers.
   - *Different data*: the WebSSO user's roles (admin or not) change what lists return. Compare
     the call counts and row counts before blaming the token.
4. Record the measurements here and in the item's progress note either way.

**Tests.** A pure helper for whatever caching rule changes (e.g. the TTL decision), with fixed
times; no network.

**Open questions.** Which pages show it (all, or some services more than others). Whether the
password user and the WebSSO user being compared have the same roles in the same project.

## 84. Server log: a restart deletes the current log file with `keep = 1`

> ✅ **Done** (built earlier, recorded 2026-11-01). Moonlight prunes old files itself
> (`server/logging.rs::prune`, at start-up and then hourly), never the current one, and no longer
> passes `max_log_files` to `tracing-appender`, so a restart appends to the current file with every
> rotation, `never` included. `[log] keep` is now a yes/no (append on restart, or start empty);
> the file count moved to `[log] max_files` (default 7, `0` = all). A numeric `keep` is read as
> `max_files` with a start-up warning (`main.rs`). Documented in `CONFIGURATION.md` and
> `moonlight.conf.example`. Tests: `a_restart_keeps_the_current_file_unless_keep_is_off` (daily
> and `never`, `max_files = 1`) and `pruning_keeps_the_newest_files_and_ignores_others`; 469 tests
> pass, both clippy runs clean.

**Goal.** Every restart of Moonlight (each `cargo leptos watch` rebuild in development, each
deploy in production) must append to the current log file, not start an empty one. Seen on
2026-10-30 with `rotation = "daily"`, `keep = 1`: `moonlight.log.2026-10-30` only held the lines
since the last start, so the Aodh error of roadmap 79 (a refused `log://` action) was gone by the
time it was looked for. The log is also the record of who wrote what (`write failed`, `login`),
so losing it on restart is losing that record.

**Cause (checked in `tracing-appender` 0.2.5, `src/rolling.rs`).** `Inner::new` runs
`prune_old_logs(max_files)` when the appender is built, before opening the current file, and the
pruning keeps `max_files - 1` files ("because we will create another log file"), oldest deleted
first. With `max_log_files(1)` (our `keep = 1`) it keeps none, so the current file is deleted and
recreated empty on every start: today's `moonlight.log.<date>` with `daily`/`hourly`, and
`moonlight.log` itself with `never`, which also defeats `logrotate` with `copytruncate`, the
setup `moonlight.conf.example` recommends for `never`. With `keep` of 2 or more the current file
survives (it is the newest); `refresh_writer` prunes the same way at each rotation, which is
right there (the previous period's file goes).

**Implementation.**

- `server/logging.rs::appender`: don't hand `keep` to `max_log_files` as it is. Options, to
  decide: (a) pass `keep + 1`, so the build-time pruning keeps `keep` files, and document that a
  rotation then briefly leaves `keep + 1`; (b) for `never`, never pass `max_log_files` (there is
  only one file, and `logrotate` owns rotation); (c) do the start-up pruning ourselves (skipping
  the current period's file) and pass `max_log_files` only for rotations. (b) is needed in any
  case; (a) is the smallest change for daily/hourly.
- Settings: `keep = 0` (keep all) stays unlimited; check how `settings.rs` validates `keep`.
- Test in `logging.rs` with a temporary directory: write a line, build the appender again with
  the same settings (a restart), and assert the first line is still in the file, for `daily`
  with `keep = 1` and for `never`; and that a stale file of an older period is still pruned.
- Docs: `CONFIGURATION.md` and `moonlight.conf.example` say what `keep` counts after the change.

## 85. Admin dashboard (Horizon's *Admin*: Compute, Volume, Network, System)

> ✅ **Done** (2026-11-01; started 2026-10-30). **Slice 1 built:** the dashboard shell and
> System › System Information. `nav::ADMIN_NAV` (one group so far, *System*, gated by
> `needs::ADMIN` = `AnyRole(["admin"])`), `/admin` routes in `app.rs` (`/admin` redirected to
> `/admin/info` until Admin › Overview existed), *Admin* in the dashboard switcher between Project
> and Identity (`layout.rs`, only with the role). `pages/admin.rs::SystemInfoPage`: tabs *Services*
> (the token's catalog, every region and interface: `os::catalog_services`, no extra call, as
> Horizon), *Compute Services* (Nova `service::list_20`), *Block Storage Services* (Cinder
> `service::list`, body unwrapped from `services`), *Network Agents* (Neutron `agent::list`,
> needs the `agent` extension, `needs::NETWORK_AGENTS`), and *Detected capabilities*
> (`ModulesCard`, moved here from `lists.rs`). `fetch::system_info` runs the three in parallel,
> each failing on its own (`model::Fallible`), and skips a service the catalog lacks (its tab is
> hidden). Timestamps normalised by `mapping::utc_rfc3339` (Nova/Cinder naive UTC, Neutron with a
> space). `api::get_system_info` calls `require_admin` (the token's roles, before any call).
> Also fixed: a page refused for a missing role (Admin, Identity › Groups/Roles) said *Service not
> available in this region*; `nav::unavailable` + `Requires::lacks_role` now show *Forbidden*,
> through a `Memo` in `layout.rs` so navigation doesn't rebuild the outlet. Tests: mappers
> (timestamps, `os-services`, agents), catalog rows per region, tabs per cloud, `Fallible`, the
> nav gate and the refusal kind. Both clippy runs clean, 403 tests pass. **Browser** (ttcp-dev,
> project with `admin`, 2026-10-30): *Admin* active in the switcher, group *System*, five tabs;
> rows match Horizon's System Information (Compute Services 15, Block Storage 6, Network Agents
> 18, Services 11 once endpoint-less services are skipped like Horizon: ttcp-dev's `ceilometer`
> has none), 3 API calls in 0.35–0.73 s, only `GET`s, no console errors. In a project without
> `admin` the switcher hides *Admin*; the *Forbidden* page itself is covered by tests, not seen.
> **System group complete (read-only), 2026-10-30:** *Defaults* (`/admin/defaults`,
> `DefaultQuotasPage`: Compute / Volume / Network Quotas tabs, *Quota Name* and *Limit*;
> `fetch::default_quotas` reads Nova's and Cinder's `default` quota class and Neutron's
> `quotas/{project}/default` in parallel, each failing on its own, reusing `mapping::quota_rows`
> and `ops::quota_label`; Nova at **2.50**, since 2.1 lacks `server_groups` and
> `server_group_members`, and 2.57 would drop the injected-file quotas Horizon lists) and
> *Metadata Definitions* (`/admin/metadata_defs`, `MetadefsPage`, needs Glance: display name
> with the namespace under it, description, resource types, public, protected;
> `fetch::metadef_namespaces` pages Glance with `limit`/`marker` through a raw GET, as the SDK's
> list has no paging). Checked on ttcp-dev against Horizon: Defaults 10 / 19 / 10 rows, same
> values (3 API calls, 0.39 s); 33 namespaces on one page (Horizon pages 20), 1 call in 2 s; no
> console errors. 406 tests pass, both clippy runs clean. Not built yet: *Update Defaults*, the
> namespace detail page and its actions (slice 4).
> **Slices 2 and 3 built (read-only), 2026-10-30:** all four groups in `nav::ADMIN_NAV`, Horizon's
> URLs in `app.rs` (`/admin` opened Hypervisors until Overview existed), one
> `#[server]` per panel in `api.rs` (`require_admin` first) and a fetcher per panel in `fetch.rs`
> (`admin_*`). Cloud-wide: *Hypervisors* (compute **2.53**, still with the usage fields gone in
> 2.88; tabs *Hypervisor* and *Compute Host*), *Host Aggregates* with the *Availability Zones*
> table, *Flavors* (`is_public=None`, compute **2.61** for `extra_specs` as *Metadata*), *Volume
> Types* with *QoS Specs* (encryption: one GET per type, as Horizon), *Group Types*, *RBAC
> Policies* (projects and networks named, `*` as *All projects*). Every project's resources:
> Instances, Images, Volumes, Snapshots, Groups and Group Snapshots (volume **3.58** for
> `project_id`), Networks, Routers, Floating IPs, Trunks, through `mapping::owned` (rows of the
> Project mappers plus *Project*, named from Keystone, and *Host*) and the `admin_list!` macro in
> `pages/admin.rs`; rows link to the Project detail pages, which open for other projects'
> instances, volumes and networks (checked). Mapper tests next to the code (owned rows,
> hypervisors/aggregates/zones, flavors, volume types/QoS/group types, RBAC).
> **Also fixed** (`components/layout.rs`): the page gate read `dialogs.caps`, filled only by a
> browser effect, so SSR used the default capabilities, where `Requires::Plugin` fails: every
> direct load of a plugin page (Trunks, Load Balancers, Stacks…) rendered *Service not
> available* until hydration. It now reads `info` inside a `<Transition>`; SSR and client agree.
> **Browser** (ttcp-dev, 2026-10-30, page loads, API calls, server time): Hypervisors 6 rows (2,
> 0.34 s), Aggregates 19 + 3 zones (2, 0.72 s), Instances 186 (4, 3.15 s), Flavors 213 (1, 1.47 s),
> Images 31 (2, 2.49 s), Volumes 322 (3, 1.22 s), Snapshots 15 (3, 1.72 s), Volume Types 4 + 1 QoS
> (6, 2.37 s), Groups 0, Group Snapshots 0 (the first count, 1, was the empty-table row; Horizon
> agrees), Group Types 1, Networks 112 (3, 1.41 s), Routers 64, Floating IPs 37, Trunks 0 (none in
> any project), RBAC 33 (3, 0.51 s). Only `GET`s, no console warnings. Row counts not compared with
> Horizon this time. 411 tests pass, both clippy runs clean.
> **Overview built, 2026-10-30, not yet seen in the browser** (compiled and tested on
> 2026-10-31 with the rest, below):
> `/admin` is `AdminOverviewPage`, in a first nav group *Admin* (`nav::matches` gives a
> dashboard's root panel only its exact path, test added); the switcher links to it.
> `api::get_admin_usage` (`require_admin`, `model::usage_range`: empty dates = this month) calls
> `fetch::admin_usage`: Nova `simple_tenant_usage::list_21` with `detailed=1`, paged by instance
> like the per-project `usage` (`limit` counts server usages across projects, so one project can
> span two pages: `mapping::tenant_usages` merges by `tenant_id` and names from Keystone, IDs for
> unknown projects). `model::ProjectUsage` sums like Horizon's `NovaUsage` (VCPUs, disk and RAM
> of servers that still exist; hours of all), `GlobalUsage::csv` follows Horizon's
> `GlobalUsageCsvRenderer` (totals, then *Project Name, VCPUs, RAM (MB), Disk (GB), Usage
> (Hours)*). The CSV is a data URL, as Project's, so `downloads.rs` is not involved.
> `pages/overview.rs` now exports `period_form` and `UsageTotals`, shared by both overviews.
> Tests: page merging and sums (`tenant_usages_merge_pages_and_name_projects`), totals and CSV
> (`global_usage_totals_every_project_and_csv_has_a_line_each`).
> **Also, 2026-10-30:** (a) the header read `dialogs.caps`, filled only after hydration, so
> after a project switch (a full reload) a non-admin saw *Admin* for a couple of seconds, and the
> plugin groups (Key Manager, Orchestration, Monitoring) appeared late. The switcher and
> `PrimaryNav` now read `info` in a `<Transition>`, and the gate sets `dialogs.caps` before
> rendering the outlet, so pages' `caps()` are right on the server too. Checked: server HTML
> and live header identical, and in project *pokemon* (no `admin`) no *Admin* link and
> `/admin/hypervisors` shows *Access denied*. (b) Zones are `AzPill`s in every table, as Project
> › Instances: Admin's Compute Host, System Information services and agents, aggregates, the
> *Availability Zones* table, volume groups, networks and routers (`widgets::AzPills`, one per
> zone), and Project's volume groups, networks, routers and load balancers.
> Trunks: ttcp-dev does have the `trunk` extension; 0 trunks across projects is real.
> **Written 2026-10-30 without builds, compiled and tested 2026-10-31** (fixes: a duplicate
> `K::SegmentationId`, two `search=` closures with generic types that `view!` can't parse, now
> named functions, four clippy lints, a nav test indexing `ADMIN_NAV` by position; the *Admin*
> group now also needs compute, as Overview is Nova's usage). Both clippy runs clean, 434 tests
> pass. Not yet seen in the browser:
> (1) Networks' *DHCP Agents* column (`NetworkRow::dhcp_agents`, `needs::DHCP_AGENTS` =
> `dhcp_agent_scheduler`): the DHCP agents are listed (`agent::list`, `agent_type`) and each
> one's `agent::dhcp_network::list` asked, one call per agent instead of Horizon's one per network
> (`mapping::dhcp_agent_counts`, tested). (2) Flavor access: `FlavorRow::access`, the project names
> under *No* in *Public*, one `flavor_access::list_21` per private flavor in parallel
> (`mapping::flavor_access`, tested). (3) Hypervisors' *Resource Provider* tab, shown when the
> catalog has `placement`: raw GETs (`resource_providers`, then each one's `inventories` and
> `usages`; the SDK's `placement` feature is off), `mapping::resource_provider` (tested), cells
> `used / total` with reserved and allocation ratio. (4) Horizon's *Hypervisor Summary* donuts
> (VCPU, memory, local disk; `Hypervisors::totals`, tested; `overview::Donut` now public with a
> `label`). (5) Admin › Networks rebuilt by hand (`AdminNetworksPage`): row checkboxes and bulk
> *Delete Networks*, *Create Network* (`ops::admin_create_network_dialog`: project, provider
> type, physical network for flat/VLAN, segmentation ID, admin state, shared, external, then
> Project's subnet steps) and each row's *Edit Network*, *Create Subnet*, *Delete Network*
> (`ops::admin_network_items`, Project's menu minus *Create Port*, for every project's
> network). New `OsAction::AdminNetworkCreate(AdminNetworkSpec)`: `POST /networks` with
> `tenant_id`, `shared`, `router:external` and `provider:*`, validated by
> `ProviderNetwork::validate` (Horizon's default types and segmentation ranges,
> `PROVIDER_NETWORK_TYPES`); dry-run test `admin_network_sends_owner_provider_and_flags`, dialog
> test, validation test. `OsAction::admin_only` and `run_action` refuse it without the `admin`
> role on the token. (6) `admin_list!` now filters columns with `available` (Floating IPs' DNS
> columns showed on clouds without DNS). (7) Admin *Edit Network*, as read from the ttcp-dev
> Horizon's form (GET only): *Name*, *Enable Admin State*, *Shared*, *External Network*;
> `OsAction::AdminNetworkUpdate` (`PUT /networks/{id}` with `shared` and `router:external`,
> dry-run test; `admin_only`), `ops::admin_edit_network_dialog`. Horizon has no provider fields
> there and ML2 refuses to change `provider:*`, so they are shown read-only in the dialog's intro
> (`i18n::provider_summary`), from `NetworkRow::provider` (`mapping::provider_network`, tested;
> Neutron returns them to admins only). (8) Horizon's *Create Network* gaps, read the same way:
> *Local* preselected; *MTU* (`AdminNetworkSpec::mtu`) and *Availability Zone Hints* (`az_hints`, new
> `ChoiceSet::NetworkZones` from Neutron's `availability_zone::list` with `resource=network`,
> `mapping::zone_choices`, tested; shown with `needs::NETWORK_AZ`); in the subnet steps,
> shared with Project's dialogs, *IPv6 Address Configuration Mode* (IPv6 only, Horizon's five
> pairs, `model::ipv6_modes`, tested) and *Host Routes* (`destination,nexthop` lines, checked by
> `validate_route` in the dialog and again in `create_subnet`): `SubnetSpec` gained
> `ipv6_ra_mode`, `ipv6_address_mode` and `host_routes`; dry-run test
> `ipv6_modes_and_host_routes_reach_the_subnet`, dialog test
> `subnet_steps_read_ipv6_modes_and_host_routes` (9) RBAC Policies named only networks: QoS
> policies and security groups now too (`mapping::rbac_policies` takes a name list per
> `object_type`; the lists are fetched only when a policy uses that type), linked to their
> Project pages; other types keep their ID. (10) RBAC writes, as Horizon's form on ttcp-dev: the
> dialog *Create RBAC Policy* (`ops::create_rbac_policy_dialog`: *Target Project* from
> `ChoiceSet::RbacTargets`, `*` first; *Action and Object Type* from `model::RBAC_KINDS`, *Shared
> QoS Policy* only with `qos`; the network from `ChoiceSet::AllNetworks` or the policy from
> `AllQosPolicies`, labelled `name (project)` by `mapping::owned_choices`, tested),
> `OsAction::RbacPolicyCreate` (`POST /rbac-policies`, kind checked on the server) and
> `RbacPolicyDelete`, both `admin_only`, with dry-run tests; `AdminRbacPoliciesPage` rebuilt by hand
> with row checkboxes, bulk *Delete RBAC Policies* and each row's *Delete RBAC Policy*. Each row
> also has *Edit Policy* (Horizon's *Update RBAC Policy*: the target project only, preselected from
> `RbacPolicyRow::target_id`; `OsAction::RbacPolicyUpdate`, `PUT /rbac-policies/{id}` with
> `target_tenant`, dry-run and dialog tests). (11) Admin › Floating IPs' controls, as Horizon's page
> and allocate form (read from ttcp-dev): the button `Allocate IP To Project`
> (`ops::admin_allocate_ip_dialog`: pool, project from the new `ChoiceSet::AllProjects`, every
> domain's, also used now by admin Create Network; optional address, checked as an IP on the server;
> description), `OsAction::AdminFloatingIpAllocate` (`POST /floatingips` with `tenant_id`,
> `admin_only`, dry-run test); row checkboxes with the bulk `Release Floating IPs`; each row's
> `Disassociate` (when mapped) and `Release Floating IP` (`ops::admin_floating_ip_items`; no
> Associate, as its ports would be the session project's). Horizon's server-side filters (project,
> IP, network, router, port, status) are not built: the table's search covers them on the loaded
> rows.
> **Browser, 2026-10-31 (partial):** Host Aggregates (19 rows + 3 zones, 21 zone pills, 2 calls)
> and Flavors (213 rows, 5 calls: the list plus each private flavor's access) render; then
> ttcp-dev stopped answering from this machine (curl to Keystone, Nova, Placement, Neutron timed
> out), so Overview and Hypervisors timed out and nothing else was checked. Fix from the log:
> Placement's calls are now bounded on their own (`PLACEMENT_TIMEOUT`, 8 s), so a slow Placement
> fails only its tab instead of the whole Hypervisors page. Also from the console: the shared
> `overview::UsageTotals` read the language in its body (Leptos warned "outside a reactive
> tracking context" on every Project › Overview); the hours are now formatted in closures; no
> new warning since. Switching dashboards made the screen blink: each of Project, Admin and
> Identity had its own `<ParentRoute view=Layout>`, so a switch rebuilt the header and fetched
> `get_session_info` again, and the header's `<Transition>`s (added for the *Admin* switcher)
> rendered nothing meanwhile. `app.rs` now nests the three dashboards (`view=Outlet`) under one
> `<ParentRoute path="" view=Layout>`; checked: three switches keep the same header element, the
> panel bar never empties, and only each page's own call is made. **Cloud refusing this machine
> for minutes** (the user saw it after Host Aggregates): the log's bursts (1,229 failed requests
> in one minute) were all Placement `inventories` / `usages`, from the *Resource Provider* tab
> loading with every Hypervisors page, two GETs per provider, all at once; Hypervisors is the
> first Compute panel. Now the tab loads only when opened (`api::get_admin_resource_providers`,
> `Hypervisors::placement` flag), and every per-item fan-out (Placement, flavor access, volume
> type encryption, DHCP agents, `net_lookups`' subnets) runs through `fetch::Bounded`, at most
> `FAN_OUT` (6) in flight (test `bounded_fan_out_caps_requests_in_flight`); AGENTS.md §6 says so.
> Lists stay one paged call each, unaffected.
> **Resource Provider tab, vGPUs** (ttcp-dev's GPU hosts): Placement calls now carry
> `placement 1.14` (`fetch::placement_get`): without it the list lacks
> `parent_provider_uuid`, and `…/traits` (1.6) failed for all 199 GPUs. Rows are a tree
> (`model::provider_tree`, tested): each compute node, collapsed by default with a ▸/▾ toggle and
> its device count, its devices under it named `pci 0000:26:01.0`; columns *vGPUs* (`VGPU`
> used/total, a host's being its devices' sum), *vGPU Type* (the `CUSTOM_*` traits, e.g.
> `CUSTOM_NVIDIA_H100_47C`; a host lists its devices' types) and *Other Resources* (any other
> class), each only when some provider has it; a *vGPU Usage* donut with "199 vGPU devices
> (PCI) on 6 hosts" (`vgpu_summary`: devices are SR-IOV functions here, not physical cards).
> Traits are asked for each host's first GPU, and for the rest only when it has custom traits;
> on ttcp-dev all do: 610 calls, 6 in flight, 4.1–4.5 s, no warnings.
> Admin › Instances' name now has Horizon's padlock (`LockIcon`, locked or unlocked), as
> Project › Instances; compiled and tested, not yet seen (the session had expired).
> **Timings vs Horizon** (ttcp-dev, 2026-10-31, full page GET each, one at a time): Moonlight
> faster on 15 of 16 Admin panels, 2–5× usually, Host Aggregates 15.0 s → 0.8 s, Networks
> 19.8 s → 1.4 s, while loading every row where Horizon pages 20 (Instances, Flavors, Images,
> Volumes, Networks). Slower only on Trunks (2.1 s vs 1.2 s: all ports are fetched even with no
> trunks).
> **Admin › Routers writes, 2026-10-31:** `AdminRoutersPage` rebuilt by hand (as Networks): row
> checkboxes with the bulk *Delete Routers*, the button *Create Router*
> (`ops::admin_create_router_dialog`, Horizon's admin form: *Project* from `ChoiceSet::AllProjects`,
> name, admin state, external network; *Enable SNAT* only with a gateway and `needs::SNAT`;
> *Router Type* with `needs::DVR`, *High Availability Mode* with `needs::L3_HA`, both *Use Server
> Default* / on / off; *Availability Zone Hints* with `needs::ROUTER_AZ` from the new
> `ChoiceSet::RouterZones`), and each row's *Edit Router* and *Delete Router*
> (`ops::admin_router_items`; Project's edit and delete, now `edit_router_item` /
> `delete_router_item`; no gateway or interface items, whose choices would be the session
> project's). New `OsAction::AdminRouterCreate(AdminRouterSpec)`: `POST /routers` with
> `tenant_id`, `enable_snat`, `availability_zone_hints`, `distributed`, `ha`, each left out when
> unset; `admin_only`. Tests: dry-run `admin_router_sends_owner_gateway_and_horizon_options`,
> dialog `admin_create_router_sends_server_defaults_as_nothing`, menu
> `admin_router_menu_is_horizons_edit_and_delete`, zones `zones_are_named_once_and_only_for_their_resource`
> (`mapping::network_zone_choices` became `zone_choices(raw, resource)` and also drops zones not
> `available`). **Fix from the browser:** ttcp-dev's Neutron answers 400 to
> `availability_zones?resource=router&state=available` while advertising
> `router_availability_zone`, so router zones are listed unfiltered and filtered by the mapper.
> **Browser** (ttcp-dev, `admin2`, dialog opened, not submitted): 64 routers, 3 API calls in
> 1.17 s; the dialog shows Name, Project, Enable Admin State, External Network, High
> Availability Mode and Availability Zone Hints (no *Router Type*: no `dvr` there); picking
> `public-alh1` shows *Enable SNAT*; row menu *Edit Router* / *Delete Router*; choice calls are
> `GET`s. Both clippy runs clean, 439 tests pass.
>
> **Slice 4, Compute writes, 2026-10-31:** every one an `OsAction` in `admin_only`, with dry-run
> tests in `actions.rs` (`flavors_are_created_private_for_projects_and_edited_like_horizon`,
> `aggregates_hosts_and_metadata`, `compute_services_and_migrations`) and menu/dialog tests in
> `ops.rs`. *Flavors*: `FlavorCreate(FlavorSpec)` (`POST /flavors`, then `addTenantAccess` per
> project: with projects the flavor is private), `FlavorDelete` (also bulk), `FlavorSetExtraSpecs`
> (*Update Metadata*), `FlavorSetAccess` (*Modify Access*, private flavors only: Nova can't change
> `is_public`). *Host Aggregates*: `AggregateCreate` (name, zone, then hosts), `AggregateUpdate`
> (an empty zone sends `null`), `AggregateSetHosts` (*Manage Hosts*), `AggregateSetMetadata`
> (removed keys `null`), `AggregateDelete`. *Hypervisors › Compute Host*: `ComputeServiceSet`
> (*Enable* / *Disable Service*, `PUT /os-services/{uuid}`, compute 2.53; no item without a UUID).
> *Instances*: `ServerMigrate` (`host` needs 2.56) and `ServerLiveMigrate` (2.30, `block_migration`
> `"auto"` unless chosen); Admin's instance menu is Project's minus the items that pick from the
> session project's resources. Two dry-run tests expected the placeholder ID raw in the path; the
> SDK encodes it (`%3Cnew%20…%3E`), as the identity test already says. **Create Flavor's layout**
> (user request): the six sizes share lines three by three (new `Field::short`; `.wizard-pane` is
> now a six-column grid, short fields span two, three below 520 px), and every `Multi` checkbox
> list longer than 8 choices gets a filter box (label or ID, every word, case-insensitive:
> `dialog::filter_matches`, tested) with an *n selected* count, so *Flavor Access* and *Modify
> Access* can find a project among ttcp-dev's 138. **Browser** (ttcp-dev, `admin2`, dialog opened,
> not submitted): two lines of three sizes; `poke` narrows 138 projects to 1. Not yet seen: the
> aggregate, compute service and migrate dialogs. Both clippy runs clean, 449 tests pass.
>
> **Slice 4 completed, 2026-10-31** (every write Horizon's Admin dashboard has; each an `OsAction`
> in `admin_only` with a dry-run test in `actions.rs`, and menu/dialog tests in `ops.rs`):
> *Volumes* (`AdminVolumesPage` by hand: row checkboxes, bulk *Delete Volumes*, *Manage Volume*;
> rows: `VolumeResetStatus` with Horizon's statuses less the current one, `VolumeMigrate` to a
> pool of the new `ChoiceSet::CinderPools` (`scheduler-stats/get_pools`) with the current host
> shown, *Update Metadata*, `VolumeUnmanage`, delete; `VolumeManage(ManageVolumeSpec)` is `POST
> /os-volume-manage` with `ref` by name or ID). *Snapshots*: `SnapshotResetStatus`, metadata,
> delete, bulk delete. *Volume Types*: `VolumeTypeCreate` (raw `POST /types`: the SDK's
> `type::create` posts to `types/{id}/action`), `VolumeTypeUpdate`, `VolumeTypeDelete`,
> `VolumeTypeSetExtraSpecs` (*View Extra Specs*, also a new *Extra Specs* column),
> `VolumeTypeSetQos` (*Manage QoS Spec Association*: disassociate, then associate; Cinder's GETs
> with `vol_type_id`, sent through `Exec` as writes; new `ChoiceSet::QosSpecs`),
> `VolumeTypeEncryptionSet` / `…Delete` (`VolumeTypeRow::encryption`, read by
> `mapping::encryption_spec`, prefills *Update Encryption*; update is `PUT
> …/encryption/provider`, as cinderclient). *QoS Specs*: `QosSpecCreate`, `QosSpecSetConsumer`,
> `QosSpecSetSpecs` (`PUT` then `delete_keys`), `QosSpecDelete`; *Create QoS Spec* in the table's
> toolbar. *Group Types*: create, edit, delete, `GroupTypeSetSpecs` (*View Specs*;
> `GroupTypeRow::specs`). *Images*: every project's image gets *Edit Image* (with *Public*),
> *Update Metadata*, *Delete Image*, bulk delete (`ops::admin_image_items`, Project's owner
> items shared). *Defaults*: *Update Defaults* on the Compute and Volume tabs
> (`DefaultQuotaUpdate`, `PUT os-quota-class-sets/default`; item 82's quota form shared as
> `ops::quotas_form`; Neutron's defaults are configuration, no button). *Metadata Definitions*:
> *Import Namespace* (JSON typed or from a file, checked in the dialog and on the server; the
> form's *Public* / *Protected* win), *Edit Namespace* (Glance replaces the fields, so all are
> sent), *Update Associations* (`ChoiceSet::MetadefResourceTypes`; added and removed resource
> types, no prefix editing), *Delete Namespace* (hidden, and not bulk-selectable, when
> protected). *Floating IPs*: admin *Associate* among the owner's instance ports
> (`ChoiceSet::AllAssociablePorts`, first cell the port's project, `Source::Of(set,
> project_id)`; `Owned` now carries `project_id`). **Settings** (`[network]`):
> `supported_provider_types` (default `["*"]`) and `segmentation_id_range` (per type `[min,
> max]`), checked at start-up (`NetworkPrefs::check_provider_types`) and used by the dialog and
> the server (`ProviderNetwork::validate(types)`); in `CONFIGURATION.md` and
> `moonlight.conf.example`. **Load:** Trunks lists every port only when there are trunks.
> **Browser** (ttcp-dev, `admin2`, dialogs opened, never submitted): Volumes (322 rows; menu
> *Update Volume Status* without the current *In-use*, *Migrate Volume* with 3 pools and the
> current host), Volume Types (4 types, 1 QoS spec; *Update Encryption* prefilled luks /
> front-end / aes-xts-plain64 / 256; QoS association preselects), Group Types; only `GET`s, no
> console errors. Then the token expired: Defaults, Images, Metadata Definitions, Floating IPs'
> *Associate* and Trunks are compiled and tested, not seen. Both clippy runs clean, 466 tests
> pass.
>
> **Browser pass and fixes, 2026-11-01** (ttcp-dev, `admin2`, dialogs opened, never submitted).
> Seen working: Overview (54 projects, 2 API calls, 0.85 s); Instances (286 rows, padlock 8
> locked, 4 calls, 3.07 s; *Migrate* and *Live Migrate* open); Hypervisors' Compute Host (6 rows,
> zone pills, *Disable Service* with a reason); Host Aggregates (create, edit and *Manage Hosts*
> prefilled, *Update Metadata* prefilled, bulk delete lists the selection); Flavors (213 rows, 5
> calls, 1.00 s; *Update Metadata* prefilled, *Modify Access* with 138 projects); Networks (112
> rows, 4 calls, 1.01 s; DHCP Agents 0 everywhere, right for OVN, which has no DHCP agents; *Edit
> Network* with the provider summary); System Information (zone pills on Compute 15 and Block
> Storage 6 rows; OVN agents have no zone); RBAC (33 rows, create and edit); Floating IPs (37
> rows, 4 calls, 2.01 s; admin *Associate* lists the owner's ports); Defaults (*Update Defaults*
> on Compute and Volume); Images (31 rows); Metadata Definitions (33 rows, the 30 protected
> without delete; *Import Namespace*, *Update Associations* prefilled); Trunks (0 rows, 0.99 s,
> was 2.1 s); Snapshots (15 rows, *Update Status* without the current one).
> **Fixed in that pass:** a required select preselected its first choice even for a choice the
> user must make: admin *Create Network*, *Create Router* and *Allocate IP To Project* picked the
> first project, and *Create RBAC Policy* picked `*` (every project) and the first network. A
> required select with an `empty_label` is now a placeholder with nothing preselected
> (`dialog::preselects`), and a required `Combo` with nothing picked says *— Select —*, not *—
> None —*. *Migrate* / *Live Migrate Instance* left out the current host and *Migrate Volume*
> the current pool (new `Source::Except(set, value)`; Nova and Cinder refuse them, Horizon leaves
> them out). *Availability Zone Hints* is hidden when its set loads empty (`Field::hide_when_empty`;
> ttcp-dev has no router zones), as Horizon drops it. Protected images get no *Delete Image* and
> can't be bulk-selected (Admin and Project). Wording: *Update Defaults* no longer says a limit
> can't be below what is used; *Import Namespace*'s counter says *Size*, not *Script size*; the
> reset-status help speaks of a resource, not a volume. Tests next to each fix (`dialog.rs`,
> `ops.rs`). Both clippy runs clean, 468 tests pass. The fixed dialogs
> are not yet seen in the browser (the token expired before the recheck: item 89).
>
> ✅ **Done, 2026-11-01.** Paging and filters for the big lists are item 88; the remaining gaps
> (RBAC object names, admin router type / HA, metadata namespace details, Horizon settings not
> built, Overview against Horizon, …) are item 89. Neutron provider attributes stay read-only
> after creation by design: ML2 refuses the update, and Horizon has no such edit either.

**Goal.** Horizon's third dashboard, next to *Project* and *Identity*, for cloud operators: every
project's resources and the cloud-wide objects (flavors, aggregates, volume types, default
quotas, services). Shown only to tokens with the `admin` role, as Horizon does. Panels as read
from the ttcp-dev Horizon on 2026-10-30 (GET only), with each table's columns and actions:

| Group / panel             | Columns                                                                                                    | Actions (table · row)                                                                                                                                                                          |
| ------------------------- | ---------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Admin › Overview          | Project Name, VCPUs, Disk, RAM, VCPU Hours, Disk GB Hours, Memory MB Hours (per project, date range)       | Download CSV Summary                                                                                                                                                                           |
| Compute › Hypervisors     | tabs *Hypervisor* (Hostname, Type, RAM used/total, Local Storage used/total, Instances; summary charts), *Compute Host* (Host, Zone, Status, State, Time since update), *Resource Provider* | · Disable Service (compute host)                                                                                                                       |
| Compute › Host Aggregates | aggregates: Name, Availability Zone, Hosts, Metadata; *Availability Zones*: Name, Hosts, Available         | Create, Delete · Edit, Manage Hosts, Update Metadata                                                                                                                                           |
| Compute › Instances       | Project, Host, Name, Image Name, IP Address, Flavor, Status, Task, Power State, Age                        | server-side filters (project, host, ID, name, image, IPs, flavor, key pair, status, AZ, changes since), Delete · Project's row actions plus Migrate, Live Migrate                              |
| Compute › Flavors         | Flavor Name, VCPUs, RAM, Root/Ephemeral/Swap Disk, RX/TX factor, ID, Public, Metadata                      | Create, Delete · Update Metadata, (Edit with `ENABLE_FLAVOR_EDIT`), flavor access (projects)                                                                                                  |
| Compute › Images          | Angular panel: every project's images, owner column                                                        | Create, Delete · Edit, Update Metadata                                                                                                                                                         |
| Volume › Volumes          | Project, Host, Name, Size, Status, Group, Type, Attached To, Bootable, Encrypted                           | filters, Manage Volume, Delete · Update Volume Status, Unmanage, Migrate, Update Metadata                                                                                                     |
| Volume › Snapshots        | Project, Host, Name, Description, Size, Status, Group Snapshot, Volume Name                                | filters, Delete · Update Status, Update Metadata                                                                                                                                               |
| Volume › Volume Types     | types: Name, Description, Associated QoS Spec, Encryption, Public; *QoS Specs*: Name, Consumer, Specs      | Create · View Extra Specs, Manage QoS Spec Association, Edit, Create/Update/Delete Encryption, Update Metadata; QoS: Create · Manage Specs, Edit Consumer, Delete                                |
| Volume › Groups           | Project, Name, Description, Status, Availability Zone, Volume Type(s), Has Snapshots                       | as Project's (item 5)                                                                                                                                                                          |
| Volume › Group Snapshots  | Project, Name, Description, Status, Group                                                                  | as Project's                                                                                                                                                                                   |
| Volume › Group Types      | Name, Description, Public                                                                                  | Create, Delete · View Specs, Edit                                                                                                                                                              |
| Network › Networks        | Project, Network Name, Subnets Associated, DHCP Agents, Shared, External, Status, Admin State, AZs         | filters, Create (provider network type, physical network, segmentation ID; project), Delete · Edit, Create Subnet                                                                             |
| Network › Routers         | Project, Name, Status, External Network, Availability Zones, Admin State                                   | filters, Create, Delete · Edit                                                                                                                                                                 |
| Network › Floating IPs    | Project, IP Address, Description, Mapped Fixed IP, Pool, Status, DNS Name, DNS Domain                      | filters, Allocate IP To Project, Release · Disassociate                                                                                                                                       |
| Network › Trunks          | Angular panel, every project's trunks                                                                      | as Project's (item 33)                                                                                                                                                                         |
| Network › RBAC Policies   | Project, ID, Object Type, Object, Target Project                                                           | Create, Delete · Edit                                                                                                                                                                          |
| System › Defaults         | tabs Compute / Volume / Network Quotas: Quota Name, Limit                                                  | Update Defaults                                                                                                                                                                                |
| System › Metadata Definitions | Name, Description, Resource Types, Public, Protected                                                   | Import Namespace, Delete · Edit, Update Associations                                                                                                                                          |
| System › System Information | tabs Services (Name, Service, Region, Endpoints), Compute Services, Block Storage Services (Name, Host, Zone, Status, State, Last Updated), Network Agents (Type, Name, Host, Zone, Status, State, Last Updated) | — (agents: none on ttcp-dev)                                                                                                         |

Moonlight's *Detected capabilities* card (`lists::ModulesCard`, roadmap 19) moves here, under
System Information, as *Also pending* already planned.

**Implementation.** L: in slices, read-only first.

1. **Shell and gating.** `components/nav.rs`: an `ADMIN_NAV` with Horizon's four groups, the group
   requiring a new `needs::ADMIN` (`Requires::AnyRole(&["admin"])`, as `needs::IDENTITY_ADMIN`),
   each panel its service (`Service("compute")`…) or microversion (groups: `VolumeMv(3, 27)`, like
   item 5); `nav::dashboard` maps `/admin/…`; the dashboard switcher in `components/layout.rs` (line
   ~86, *Project* / *Identity*) gets *Admin* between them, Horizon's order, when `needs::ADMIN` is
   met. Routes under a `ParentRoute path!("/admin")` in `app.rs`, Horizon's URLs
   (`/admin/hypervisors`, `/admin/aggregates`, `/admin/volume_types`, `/admin/defaults`,
   `/admin/metadata_defs`, `/admin/info`…). Every admin server function also refuses a token without
   the role (`os::token_is_admin`, `ErrorKind::Forbidden`) before any call: the menu is not the
   gate, and a 403 from Nova should not be the first answer either.
2. **System and cloud-wide reads.** System Information (`identity::v3::service`/`endpoint`
   lists, `compute::v2::service::list_20`, `block_storage::v3::service`, `network::v2::agent`),
   Hypervisors (`compute::v2::hypervisor::list_detailed_21`; resource providers via Placement,
   which the SDK may lack: check, else a raw GET through a `JsonRequest`-style read), Host
   Aggregates (`aggregate::list_21`, `availability_zone` detail), Flavors (`flavor` list with
   `is_public=None` to include private ones), Defaults (`quota_class_set` of `default` for
   compute and volume; Neutron `quota` defaults), Metadata Definitions (`image::v2::metadef`),
   Volume Types and QoS (`block_storage::v3::r#type`, `qos_spec`), Group Types (`group_type`),
   RBAC Policies (`network::v2::rbac_policy`), and the Overview usage
   (`simple_tenant_usage` list, as `fetch.rs` already reads one project's around line 1012).
3. **Every project's resources.** Instances (`all_tenants=true`), Volumes and Snapshots
   (`all_tenants`), Groups, Group Snapshots, Images (no owner filter), Networks, Routers,
   Floating IPs, Trunks (no `tenant_id` filter, the opposite of AGENTS.md §6's rule for Project
   panels). Reuse the Project mappers and add a *Project* column with names from Keystone's
   project list (`soft()`, IDs on failure) and *Host* where Horizon shows it
   (`OS-EXT-SRV-ATTR:host`, `os-vol-host-attr:host`). Lists can be large: decide whether
   Horizon's server-side filters and `FILTER_DATA_FIRST` (an empty table until a filter is
   given) are needed now or join the paging bullet of *Also pending*; measure on ttcp-dev
   (instances 20+, routers 64, floating IPs 37 seen).
4. **Writes**, each an `OsAction` with a dry-run test: flavors (create, delete, extra specs,
   access), aggregates (create, update, add/remove host, metadata), compute service
   enable/disable (`service::set_253`), instance migrate / live-migrate, volume reset status,
   migrate, manage/unmanage, snapshot reset status, volume types and encryption, QoS specs and
   association, group types, default quotas (`quota_class_set` update; item 82's quota dialog),
   network create with provider attributes, RBAC policies, metadata namespaces. Destructive
   ones through `Dialog::confirm`.

Settings (`CONFIGURATION.md`, `moonlight.conf.example`): Horizon's `ENABLE_FLAVOR_EDIT`,
`FILTER_DATA_FIRST`, and the Neutron provider network types and segmentation ranges
(`OPENSTACK_NEUTRON_NETWORK` `supported_provider_types`, `segmentation_id_range`).

Open questions: whether the Admin views of Project resources reuse the Project pages with a
"scope" flag or get their own list functions (the detail pages can probably be shared); Keystone
system scope on clouds that enforce it (*Also pending*); whether *Overview*'s CSV download goes
through `downloads.rs`.

## 86. Usage Summary: localised thousands separators

> ✅ **Done** (2026-11-01). `i18n::grouped(lang, v, places)` groups `decimal`'s integer part:
> `1,234,567.89` in English, `1.234.567,89` in Spanish, four-digit numbers ungrouped in Spanish
> (`1234,50`, RAE / CLDR). It keeps the sign and never shows `-0.00` (roadmap 60).
> `pages/overview.rs::UsageTotals` uses it for *Active Instances* and the three hour totals,
> read reactively; the CSV stays plain. Horizon's `_usage_summary.html` uses Django's
> `floatformat:2`, ungrouped by default (read in its source, not seen). Test
> `grouped_splits_thousands_by_language`; 469 tests pass, both clippy runs clean. Not seen in the
> browser: the session had expired. The helper can be reused elsewhere (quota counts, Admin
> Overview), one call each.

**Goal.** Project › Overview › *Usage Summary* shows its totals without digit grouping: a
month of a busy project reads `123456.78` VCPU-hours, hard to scan. Group the integer part by
the UI language: `123,456.78` in English (US), `123.456,78` in Spanish (Spain). Check what
Horizon shows first (not checked when the item was added).

**Implementation.**

- `i18n.rs`: a grouped variant next to `decimal` (e.g. `grouped(lang, v, places)`, or a flag
  on `decimal`), splitting `model::fixed`'s output at the decimal point and inserting `,` (EN)
  or `.` (ES) every three digits from the right, keeping the sign and the "never `-0.00`" rule
  of roadmap 60. Spanish (RAE, and CLDR's `es` with minimum grouping digits 2) leaves
  four-digit numbers ungrouped (`1234,50`, but `12.345,50`): follow that.
- `pages/overview.rs::UsageSection`: the three hour totals (`decimal(l, …, 2)`) and
  *Active Instances* use it; *Active RAM* goes through `mib`, which is already short.
- The CSV (`model::UsageSummary::csv`) stays ungrouped with a decimal point: it is read by
  spreadsheets and scripts, as Horizon's is.
- Tests in `i18n.rs` next to `decimal_uses_a_comma_in_spanish`: `1234567.891` → `1,234,567.89` /
  `1.234.567,89`; `1234.5` → `1,234.50` / `1234,50`; `999.99`; negatives; `-0.0` → `0.00`.

Open question: the same grouping could apply elsewhere (quota donuts' counts, Admin Overview
of item 85, table cells with large counts); this item covers the Usage Summary only, the helper
makes the rest a one-line change each.

## 87. Long bulk actions run in the background, with a progress notification

> ✅ **Done** (2026-11-01). `[ui] background_batch_from` (default 10,
> `0` = every batch in its dialog) in `prefs::Prefs` and `settings::Ui`, documented in
> `CONFIGURATION.md` and `moonlight.conf.example`. `components/jobs.rs`: a `Jobs` context (provided
> in `layout.rs` next to `Dialogs`) and `JobsTray`, fixed bottom-right (`z-index: 30`, below menus
> and modals; `style/main.css`), one card per job with `role="status"` / `aria-live="polite"`.
> `dialog.rs`'s submit hands an `OsAction::Batch` of at least that many items (changed from *more
> than* on 2026-11-01: a limit of 5 kept a 5-item delete in the dialog) to `Jobs::start` and closes
> the dialog. The items are sent in order, `jobs::CHUNK` = 5 per
> `run_action(OsAction::Batch(chunk))`, so every server check runs unchanged and no job state lives
> on the server. The card shows the title, a bar with `n / m` and *keep this tab open* while
> running; failures inline (label: OpenStack's error) as they come; at the end *n done, m failed*.
> It fades after 6 s when everything was sent and nothing failed, and stays until closed otherwise.
> Dry-run says nothing was sent, with the requests in a `<details>` when `[ui] show_requests`. An
> expired session stops the job (*Stopped after n of m*, sign-in link); a chunk refused as a whole
> (writes off, forbidden) stops it with that error. `dialogs.version` is bumped after each chunk
> sent for real, so the table refreshes as rows go. Decided: every `OsAction::Batch` follows the
> rule (start, stop, release, delete); the chunk size is a constant, not a setting; failures are
> listed on the card, not in a dialog. Tests (`jobs.rs`, `i18n.rs`, `settings.rs`): threshold (`0`,
> below, equal, above, not a batch), chunks (order, sizes), counters with failures, fading vs
> dry-run, expired and refused chunks, the card texts. Both clippy runs clean, 475 tests pass.
> **Browser** (ttcp-dev, writes on, run by the user, 2026-11-01): with
> `background_batch_from = 5`, a 6-instance *Delete Instances* closed the dialog and the card
> counted up; the log shows two `run_action` calls 0.4 s apart (5 items, then 1), twice. A
> 5-item delete stayed in the dialog, as the first rule (*more than*) said, so the rule became
> *at least*; that change is tested, not yet seen. Still capped at `MAX_BATCH` = 100 per
> selection (`ops::bulk`); chunking would allow more, a separate decision.
> **Style** (2026-11-01, approved by the user): a plain toast, even 1px border, no coloured edge;
> the state is a dot before the title (blue pulsing while running, green done, red failed) and
> the bar's colour (`.job-card` `--job`).

**Goal.** A bulk action over many rows (*Delete Instances*, *Delete Volumes*, *Release Floating
IPs*…) is one `run_action` call today: the server runs the `OsAction::Batch` items one after the
other (`actions::batch`, at most `MAX_BATCH` = 100) and answers only when all are done, so the
dialog sits on *Working…* for as long as that takes (tens of seconds for 40 instances) and looks
stuck, with no way to see how far it got. With more than a configurable number of items (default
10), the dialog should close on submit and a notification in a corner of the screen should show
the progress instead: the action's title, `12 / 40` with a bar, failures as they happen (the
item's name and OpenStack's error), and at the end a summary (`38 deleted, 2 failed`) that stays
until dismissed when something failed and fades out otherwise. The user can keep working,
navigate, and start another bulk action, which gets its own notification. Horizon has nothing
like it (it submits one request per selected row and reloads the table); this is Moonlight's own
improvement. At or under the threshold the dialog keeps today's behaviour (per-item results in
the dialog).

**Implementation.**

1. **Setting:** `[ui] background_batch_from` (default `10`; `0` keeps every batch in the dialog),
   in `prefs::Prefs` so the browser has it (`server/settings.rs` validates it,
   `CONFIGURATION.md` and `moonlight.conf.example` document it, as roadmap 29's other `[ui]` keys).
2. **Progress needs several requests:** split the batch in the browser and send its items in
   order (or in small chunks, e.g. 5 at a time, still `run_action(OsAction::Batch(chunk))`), so
   each answer advances the counter. Every chunk goes through `run_action` as now: the checks
   (`check_ids`, `admin_only`, plugins, identity safety, `[writes] mode`) stay on the server,
   unchanged, and dry-run still answers each chunk with its previews. No server-side job state,
   so nothing to clean up if the user closes the tab (the rest just isn't sent: say so in the
   notification's help). Alternative to weigh: one streamed server function; more moving parts
   (axum streaming, Leptos server-fn streaming), so prefer the chunked calls unless measurements
   show the per-request overhead (session rescope, about 0.1 s) matters.
3. **Where it lives:** `components/dialog.rs`'s `submit` (around `run_action(action)`): when the
   built action is an `OsAction::Batch` longer than the threshold, close the dialog and hand the
   items to a new `components/jobs.rs`, a `Jobs` context (next to `Dialogs`, provided in
   `components/layout.rs`) holding a list of jobs (`title`, `total`, `done`, `failed:
   Vec<ItemResult>`, `mode`), and a `JobsTray` component rendered once in the layout, fixed at
   the bottom-right corner (`position: fixed`, above the footer, below modals), one card per job
   with `role="status"` / `aria-live="polite"`, a close button once finished. Bump
   `dialogs.version` after each chunk in `[writes] mode = on`, so the table behind refreshes as
   rows go away. Dry-run: the card says nothing was sent and links to the previews (`Outcome`'s
   view, in a dialog on click).
4. **Errors:** an `Unauthenticated` answer (token expired mid-way) stops the job and says how many
   were done and that the session must be renewed; other errors are per item, as now
   (`ItemResult`), and the job continues.
5. **i18n** (both languages): the card's texts (`Deleting… n / m`, `n done, m failed`, `Nothing
   was sent (dry-run)`, `Stopped: session expired`).
6. **Tests:** pure helpers next to the code: the split into chunks (order kept, sizes), the
   threshold decision (`0`, equal, above), the job counters from a sequence of `ActionOutcome`s
   (with failures and an expired session). Browser check in dry-run with a selection above the
   threshold (Admin › Volumes has 322 rows on ttcp-dev): the dialog closes, the card counts up,
   and `read_network_requests` shows one `run_action` per chunk.

Open questions: the threshold's default (10 as proposed) and whether the chunk size should be a
setting too; whether a finished card with failures should also list the failed items in the
dialog's result view (clickable) or only inline; whether non-delete bulk actions (*Start
Instances*, *Release Floating IPs*) follow the same rule (proposed: every `OsAction::Batch`).

## 88. Server-side paging and filters for the big Admin lists

> 🔗 **Issue:** [#10]
>
> ✅ **Done (2026-11-03/05), slices A–E: every Admin list of the table below is paged,
> filters and sorts on the server and counts on request, and so are the big Project panels with
> `[ui] paged_lists = "all"`; checked on ttcp-dev.** The design
> (settled with the user): *Prev* uses a marker stack kept by the page (the URL holds only the
> current marker); filtering runs on the server across every record (no "this page only" search
> box on paged lists); `page_size` defaults to 100; paging covers the Admin lists by default and
> the Project panels only when `[ui] paged_lists = "all"`.
>
> Built as the slice A plan below: `[ui] page_size` / `paged_lists` (`server/settings.rs`,
> `prefs::Prefs::page_size_for`, `CONFIGURATION.md`, `moonlight.conf.example`); `ListQuery`,
> `Page<T>`, `PagedList` with its filter and sort tables (`model.rs`); `server/paging.rs`
> (`params`, `cut`); `fetch::page_raw` (one raw GET with `limit = page_size + 1`) and
> `admin_instances_page`; `api::list_admin_instances(q)`; `components/pager.rs` (`FilterBar`,
> `Pager`, `use_list_query`, `with_marker`, `with_filter`); `AdminInstancesPage`. With
> `page_size = 0` the page renders today's whole table.
>
> Changes from the plan, found on ttcp-dev:
>
> - **Boot-from-volume images are filled in after the table shows** (the user's choice). ttcp-dev
>   boots every server from a volume, so reading each row's volumes before answering cost
>   100–113 calls and 9.5–11 s a page, against ≈3 s for the old whole list. Cinder can't batch
>   them: a probe of `volumes/detail?all_tenants&id=a&id=b…` (GET) answered 1 of 50, it keeps
>   only the last `id=`. Now the page leaves the *Image* of those rows empty with their attached
>   volumes in `Instance::boot_volume_ids`, and the page calls `api::get_admin_boot_images` in
>   chunks of `model::BOOT_IMAGE_CHUNK` (50) volume IDs, a server never split across two
>   (`pages/admin.rs::boot_chunks`). The server reads them `FAN_OUT` at a time
>   (`fetch::admin_boot_images`, at most `MAX_BOOT_VOLUMES` = 100 a call), and the pure
>   `mapping::boot_images` picks each server's boot volume from the volumes' attachments. The
>   cell shows "…" until then, and "-" if nothing was found or the call failed.
> - **`with_marker` used `ParamsMap::replace`**: `insert` adds a value, so each *Next* piled up
>   `?marker=a&marker=b`.
> - **The filter bar navigates through the router**: a plain GET `<form>` reloaded the whole app
>   on every filter. It stays a GET form for clicks before hydration.
>
> Tests: `paging::tests` (exact pairs, `limit`, refused field / sort / marker, bounded values,
> Nova sort, `cut`), `pager::tests` (query round trip, one marker after *Next*, a new filter
> keeps the sort and drops the marker, row numbers), `mapping` (`instances_page` keeps Nova's
> order and marks only boot-from-volume rows, `boot_images`), the chunking test in
> `pages/admin.rs`, settings (defaults, 1000 cap, `0` = whole list).
>
> Measured on ttcp-dev (GET only, `page_size = 50`, more than 200 instances): each page 2 API
> calls, 1.4–2.5 s on the server (one 3.9 s), against ≈3 s for the whole list. Page 2's 48
> boot-volume images were all in by 7.3 s after the click (≈4 s for ~50 volumes). *Next* /
> *Previous* walk pages 1–3 and back with the right rows and one `marker`. Filters: host 9
> rows, all on that host; name `WIN-2025` 6 rows (Nova matches substrings); project
> *public-images* 12 rows, all its own; *Clear* back to page 1; `?f=tenant_id` refused with
> *Invalid request* before reaching OpenStack. `read_network_requests` shows only GETs.
>
> **Slice B (2026-11-04).** `PagedList::{Volumes, Snapshots, FloatingIps}` with their filter
> and sort tables (`model.rs`); `fetch::page_raw` takes the four lists and returns `RawPage`
> (rows, next marker, Cinder's `count`); `admin_volumes_page`, `admin_snapshots_page`,
> `admin_floating_ips_page`; `api::list_admin_{volumes,snapshots,floating_ips}(q)` (whole lists
> through `api::whole` when `page_size = 0`); the pages share `pages/admin.rs::paged_table`.
> Probes on ttcp-dev (GET): Nova keeps only the last `uuid=` and ignores `id=`, so like Cinder it
> can't name several servers in one request; Cinder 3.45 takes `with_count` with `name~`.
> Hence:
>
> - **Names fill in after the table** (the rule the user chose for boot images in slice A):
>   Volumes' *Attached To* servers, Floating IPs' instances, Snapshots' volume and host. One
>   generic `api::get_admin_names(NameKind, ids)` (`fetch::admin_names`, `by_ids` reads
>   `servers/{id}` or `volumes/{id}` `FAN_OUT` at a time, at most `MAX_LATE_NAMES` = 100), sent
>   in chunks of 50 by `components/pager.rs::load_late` into a `LateNames` map; `late_text`
>   shows "…", then the name, or the ID when not found. `LateNames.active` is false on a whole
>   list, whose rows come named.
> - **Floating IPs' pools** come in one `networks?id=…&id=…&fields=id&fields=name` GET (Neutron
>   repeats a filter as *any of*), with the page.
> - **Cinder versions** (`paging::cinder`, pure): from 3.45 `with_count=true` (the pager reads
>   "of N"), from 3.34 `name~` (substring), below or unknown the exact `name` and no header.
> - **Exact filters say so**: `FilterKind::Exact` (addresses, hosts, IDs, zones) shows *Exact
>   value* instead of *Search* (Neutron found nothing for a partial address).
>
> Tests: `paging` (Cinder colon sort and `name~`, Neutron without `all_tenants`, `cinder` per
> microversion, which filters are exact), `mapping` (page variants keep the API's order,
> `pool_ids`, `late_name`), `pager::late_names_go_in_chunks_each_id_once`.
>
> Measured on ttcp-dev (`page_size = 50`; "before" with the same build on a second port and
> `page_size = 0`):
>
> | List         | Rows | Before (whole list)  | After (one page)                                      |
> | ------------ | ---- | -------------------- | ----------------------------------------------------- |
> | Volumes      | 346  | 3 calls, 1.58–2.90 s | 2 calls, 0.46–1.00 s, "of 346"; 39 servers in ≈3 s    |
> | Snapshots    | 14   | 3 calls, 1.85–3.28 s | 2 calls, 0.86 s; 28 volume names and hosts by 1.9 s   |
> | Floating IPs | 35   | 4 calls, 0.84–1.16 s | 3 calls, 0.77–1.59 s; 9 instances by 4.3 s            |
>
> Floating IPs cost the same on a cloud this small; the page no longer grows with it. Filters
> checked: Volumes name `image-` (16 of 16, all matching), host (94, one host), status
> *available* (125), bootable *false* (39); Floating IPs address (1; a partial address finds 0),
> status *DOWN* (23), project (5, all its own). *Next* / *Previous* on Volumes keep one marker
> and "of 346".
>
> **Slice C (2026-11-04).** Tried by the user on ttcp-dev, who found it working (2026-11-05); no
> timings were recorded. `PagedList::{Networks, Routers, Trunks, Images, VolumeGroups,
> GroupSnapshots}` with their filter and sort tables (`model.rs`; Neutron's `NEUTRON_SORTS` are
> name and status); `page_raw` arms (groups send `GROUP_PROJECT_MICROVERSION`, volume 3.58);
> `fetch::admin_{networks,routers,trunks,images,volume_groups,group_snapshots}_page`;
> `api::list_admin_*` of those six take `ListQuery` (whole lists through `whole` with
> `page_size = 0`). Lookups bounded by the page, all on the server before answering (no late
> names: each is one or two GETs):
>
> - Networks: subnets by `subnets?network_id=…&fields=id&fields=name&fields=cidr`; the DHCP
>   counts stay one call per agent.
> - Routers: gateways by `networks?id=…` (`mapping::gateway_ids`).
> - Trunks: parent and sub-ports by `ports?id=…&fields=id&fields=name`
>   (`mapping::trunk_port_ids`), instead of every port of the cloud.
> - Group Snapshots: their groups by `groups/{id}`, `FAN_OUT` at a time.
> - Groups: types stay whole, and so does `group_snapshots/detail?all_tenants` for *Has
>   Snapshots* (Cinder filters group snapshots by one `group_id` only); it grows with the
>   cloud's group snapshots, usually a handful.
>
> `fetch::neutron_where(path, filter, values, fields)` generalises the old `networks_by_ids`.
> The pure mappers got order-keeping `_page` variants (`networks_page`, `routers_page`,
> `trunks_page`, `images_page`, `volume_groups_page`, `group_snapshots_page`) and the ID helpers
> above, sharing `mapping::distinct`. `pages/admin.rs`: Images, Networks and Routers use
> `paged_table`; `admin_list!` (Trunks, Groups, Group Snapshots) is now the paged macro, and
> `paged_table` takes `Option<Select>` so these lists still have no checkbox column. Filters:
> Neutron's and Glance's names are exact (`FilterKind::Exact`), Glance's project is `owner`;
> Cinder groups take `name`, `project_id`, `status` exact (an admin may filter on any column,
> per `reject_invalid_filters`; unverified). New label `K::FilterPortId`.
>
> Tests: `paging::slice_c_lists_map_their_filters_and_sorts`,
> `paging::every_list_names_by_its_first_filter_and_only_cinder_volumes_take_like` (also: no key
> twice, every list sorts) and
> `mapping::slice_c_pages_keep_the_apis_order_and_name_from_the_pages_lookups`. 529 tests pass.
>
> Slice C's filters were tried with slice D's checks below; no before/after timings (not
> needed, the user's call, 2026-11-05).
>
> **Found while doing slice C, fixed 2026-11-05:** at `page_size = 1000` the request asked for
> `limit=1001`, but Nova and Glance cap a page at 1000 by default (`max_limit`,
> `api_limit_max`), so `cut` saw no extra row and never offered *Next*. `[ui] page_size` is now
> 1–999 (`settings::MAX_PAGE_SIZE`, its test, `CONFIGURATION.md`, `moonlight.conf.example`).
>
> **Slice D (2026-11-05).**
>
> - **Server-side sort.** `Col::server_sort(key)` and the `DataTable` prop `server_sort:
>   ServerSort { keys, current, on_sort }` (`components/table.rs`). On a paged table, a header
>   whose key is in `PagedList::sorts` sorts every record: the click cycles ascending,
>   descending, the API's order (`table::next_server_sort`) and navigates with
>   `pager::with_sort`, which keeps the filter and drops the marker (the stack resets when the
>   marker goes). Its title says *Sorts every row, on the server*; the other sortable headers
>   keep the client sort with *Sorts only the rows on this page*. The keys come from the headers
>   (`pages/admin.rs::server_key`: *Name*, *Status*, *Size*, *Age* / *Created*, *Host*,
>   *IP Address*), applied by `with_server_keys` in `paged_table` and on Admin › Instances; a
>   key the list's API lacks is ignored, so e.g. Volumes' *Host* still sorts the page.
> - ***Count all.*** `api::count_admin(list, q)` → `fetch::admin_count`: the filter of `q` (not
>   its sort or marker, `paging::count_params`), the lightest list (`list_request` with
>   `brief`: Nova `servers`, Cinder without `/detail`, Neutron `fields=id`), 1000 rows a request
>   until an empty answer (`paging::count_step`: a short page may be the API's own cap), at most
>   `MAX_COUNT_PAGES` = 100 requests or 15 s (`COUNT_BUDGET`, under the 20 s
>   `REQUEST_TIMEOUT`); stopping early returns `RowCount { more: true }`, read "of 100000+".
>   Cinder at 3.45 answers `count` in one request. `page_raw` and the count share
>   `fetch::list_request`.
> - The pager (`components/pager.rs`): `PagerState { markers, total }` replaces `MarkerStack`,
>   created by the page so a count survives *Next* and a new sort. *Count all* shows only
>   without the API's count; while running it reads *Counting…*, on failure *Could not count*
>   and the link again. `shown_total` keeps a count only for its filter and `data_version` (a
>   write makes it stale). Style `.pager .count-all` (`--accent`).
>
> Tests: `table::a_server_sorted_header_cycles_like_a_client_one`,
> `pager::a_new_sort_keeps_the_filter_and_drops_the_marker`,
> `pager::a_count_shows_only_for_its_own_filter_and_data`,
> `paging::a_count_ignores_the_sort_and_asks_neutron_for_ids_only`,
> `paging::a_count_goes_on_until_an_empty_answer`,
> `admin::every_server_sort_key_comes_from_a_header`, and `page_range`'s "of N+". 535 pass.
>
> **Checked on ttcp-dev (2026-11-05, GET only, `page_size = 50`, session in an admin project).**
> Every list × server sort × direction was fetched; two sorts the cloud refuses were dropped
> from `PagedList::sorts` (their headers now sort the page, and a hand-made `?sort=` gets
> *Invalid request* before OpenStack):
>
> - Instances by *Host*: Nova answers `sort_key=host` with HTTP 500 (multi-cell listings merge
>   the cells' rows in Python, and a server with no host can't be compared).
> - Snapshots by *Size*: HTTP 400, a snapshot's column is `volume_size`.
>
> The rest order as expected: Instances by name across pages 1–3 and back (Nova uses the
> database collation: case-insensitive, `_` after letters), by status (Nova's `vm_state`, so
> *Error* and *Rebuild* rows, both `vm_state = error`, interleave), by age; Volumes by size and
> name (unnamed volumes, shown by ID, first); Images by size and name; Networks, Routers by
> name and status; Floating IPs by address (Neutron compares text: `192…`, `217…`, `80…`).
> *Count all*: Instances 189 in 0.82 s, kept across *Next* and a new sort, dropped by a new
> filter (name `lgr`: 35 in 0.41 s); Networks 115 in 0.72 s; Routers 64 in 0.41 s; Images 31,
> Floating IPs 36, Trunks 1 in 0.2–0.3 s; Groups and Group Snapshots 0 (the brief Cinder
> lists take `limit` / `marker` without error). `/api/` requests: GETs only.
>
> Filters tried one by one, all applied (a made-up value finds 0, not the whole list):
> Instances `ip` (matches a part: `10.10.0.` 18 rows), `zone` (alh1, mad1), `ip6` (0 rows; the
> cloud has no IPv6 to confirm a match); Volumes `zone`; Snapshots `volume`; Floating IPs
> `fixed` (whole address only), `network` (28, 3 and 3 rows per pool, each its own), `router`
> (4, among them the one whose detail names that router); Trunks `port`. Groups' `name` and
> `status` answer without error but the cloud has no groups to match.
>
> **Instances' `flavor` and `image` take IDs only**: a typed *A3.4-16* or *cirros-0.6.3* found
> 0. `FilterKind::Project` became `FilterKind::Pick(ChoiceSet)`: Project
> (`AllProjects`), Flavor (`Flavors`) and Image (`Images`) are picked by name in a `Combo` that
> sends the ID (`pager::FilterBar` loads the field's set on choosing it; a late answer for a
> field left since is dropped). Checked: flavor *A3.4-16* → `?f=flavor&q=12003`, 9 rows, all
> that flavor; image *cirros-0.6.3* → 1 row; the projects' list (140) still loads.
>
> Tests: `paging::sorts_the_test_cloud_refused_are_not_offered`,
> `paging::nova_flavor_and_image_filters_are_picked_by_name_and_send_the_id`, the settings test
> at 999. 538 pass.
>
> **Slice E (2026-11-05), built and checked on ttcp-dev.** With `[ui] paged_lists = "all"`,
> Project › Instances, Volumes, Snapshots, Floating IPs, Routers and Images are paged as the
> Admin lists;
> with `"admin"` (the default) their server functions answer the whole list (`api::whole`) and
> the page shows its search box as before.
>
> - **Server.** `paging::params_in(list, project, q, limit)`: in a project, Nova and Cinder drop
>   `all_tenants` (a project token lists its own), Neutron adds `project_id` (AGENTS.md §6),
>   Glance keeps the whole Project › Images query. `model::ListScope` and
>   `PagedList::filters_in(scope)` drop *Project* and *Host* on a Project panel, and `params_in`
>   refuses them there. `fetch::{instances,volumes,snapshots,floating_ips,routers,images}_page`;
>   `page_raw` and `count_rows` (was `admin_count`) take the project.
> - **API.** `list_instances`, `list_volumes`, `list_snapshots`, `list_floating_ips`,
>   `list_routers`, `list_images` take the URL's `ListQuery` and answer a `Page`.
>   `count_admin` became `count_rows(list, scope, q)` (Admin scope still requires the role);
>   `get_admin_names` / `get_admin_boot_images` became `get_late_names` / `get_boot_images`
>   without `require_admin`: they are `servers/{id}` / `volumes/{id}` GETs with the session's
>   token, so OpenStack decides what each user may read.
> - **Client.** `pager::paged_table`, `with_server_keys` and `server_key` moved from
>   `pages/admin.rs` to `components/pager.rs` with a `scope` (and a row drawer, for Images);
>   `FilterBar` and `Pager` take `scope` (default Admin). `lists::paged_page!` is `list_page!`
>   on a `Page`, with an optional `late = (NameKind, ids)` for cells named after the table
>   shows (Volumes' attachments, Snapshots' volumes, Floating IPs' instances: `late_attachments`
>   moved to `lists.rs`). Project › Instances uses `paged_table` and the boot-image chunks
>   (`late_image_cell`, `boot_chunks`, `load_boot_images`, moved to `pages/instances.rs`).
> - **Left whole on purpose.** Project › Networks merges three Neutron lists (own, shared,
>   external) that one marker can't page. There is no Project › Ports panel, so the Ports the
>   plan named have nothing to page.
>
> Tests: `paging::a_project_panel_lists_its_own_project_only` (scoping, refused filters, a
> count keeps the scope); `server_key`'s and `boot_chunks`' tests moved with them. Both clippy
> runs clean, 539 pass.
>
> **Checked on ttcp-dev (2026-11-05, GET only, `paged_lists = "all"`, `page_size = 3`,
> session in *pokemon*, a project without the admin role).** Instances: 7 servers in three
> pages, *Next* / *Previous* with the right row numbers, *Count all* 7 (the Admin count is 189),
> server sort by name both ways across pages, status `SHUTOFF` → the 2 stopped servers, the 7
> boot-from-volume images filled in after the table; a hand-made `?f=project&q=…` gets *Invalid
> request* before OpenStack. Volumes: Cinder's own total (8), attached instances named. Floating
> IPs: 1 (the cloud has 36); Routers: the project's 3 (64 cloud-wide), external networks named;
> Images: 23 visible in Glance's order, row drawers, *Next*. Filter fields have no *Project* /
> *Host*. `/api/` requests: GETs only (`count_rows?…&scope=Project`), no console errors. Admin ›
> Instances in *admin2* unchanged after the refactor (9 filter fields, count 189, boot images).
>
> Not checked: Snapshots' late volume names (*pokemon* has no snapshots), a floating IP's late
> instance name (its only one is unassociated), and timings before and after on a large project
> (the test cloud's biggest project has 7 servers).
>
> Item 89's `FILTER_DATA_FIRST` waits for this item.

**Goal.** Every Admin list loads every project's resources in one go (`Pagination::All` in
`fetch::list_where!` / `list_all!`), so its load time grows with the cloud: on ttcp-dev Admin ›
Instances takes about 3 s with 186 instances and 322 volumes, adding 100 instances in *pokemon*
added about 10%, and a cloud with thousands of servers would keep the page waiting well past
10 s (plus the browser drawing every row). A page should cost the same whatever the cloud's
size: show one page of rows (100 by default, configurable), with *Prev* / *Next*, and filter and
sort on the server. Horizon does this with `API_RESULT_PAGE_SIZE` (20) and marker links, shows
no total, and filters Admin › Instances server-side (project, host, name, IP, image, flavor,
status, availability zone…).

Lists in scope, in this order (the largest first; measure each on ttcp-dev before and after):

| List                    | Fetcher (`server/fetch.rs`) | List API, paging                                    | Lookups that also grow             |
| ----------------------- | --------------------------- | --------------------------------------------------- | ---------------------------------- |
| Compute › Instances     | `admin_instances`           | Nova `servers/detail?all_tenants`, `limit`/`marker` | every project's volumes, images    |
| Volume › Volumes        | `admin_volumes`             | Cinder `volumes/detail?all_tenants`, same           | `all_servers_brief`                |
| Volume › Snapshots      | `admin_snapshots`           | Cinder `snapshots/detail?all_tenants`, same         | every project's volumes            |
| Network › Floating IPs  | `admin_floating_ips`        | Neutron `floatingips`, `limit`/`marker`             | `all_networks`, `all_servers_brief` |
| Network › Networks      | `admin_networks`            | Neutron `networks`, same                            | every subnet                       |
| Network › Routers       | `admin_routers`             | Neutron `routers`, same                             | `all_networks`                     |
| Network › Trunks        | `admin_trunks`              | Neutron `trunks`, same                              | every port (only with trunks)      |
| Compute › Images        | `admin_images`              | Glance `images`, `limit`/`marker`                   | —                                  |
| Volume › Groups, Group Snapshots | `admin_volume_groups`, `admin_group_snapshots` | Cinder, `limit`/`marker` | groups, types               |

Small cloud-wide lists (flavors, aggregates, hypervisors, volume types, RBAC, metadefs) stay
whole. Project panels stay whole too (item 27 measured them small); they can reuse this later.

**Implementation.** The old *Also pending* paging bullet (`page_size`, `result_limit`) is folded
into this item.

**Decisions.**

- *Prev*: the page keeps the markers it walked in a signal (a stack). *Next* pushes the current
  marker and navigates to `?marker=<last row id>`; *Prev* pops one. On a pasted or reloaded URL
  with a marker and an empty stack, *Prev* reads *First page* and drops the marker. No reversed
  queries on the server.
- Search: a paged list has no client-side search box. Its toolbar shows a **filter bar**, one
  field and one value at a time like Horizon's admin filter, sent to the API, so it searches
  every record. The default field is *Name*, so typing in the box and pressing Enter searches
  names cloud-wide.
- `page_size = 0`, or a list not covered by `paged_lists`, keeps today's whole list with the
  client search box, unchanged.
- One filter at a time (Horizon's model). Several at once can come later; `ListQuery` keeps one.

**Slice A: infrastructure and Admin › Instances.**

1. **Settings** (`server/settings.rs`, `prefs::Prefs`, `CONFIGURATION.md`,
   `moonlight.conf.example`, tests next to the `background_batch_from` ones):
   `[ui] page_size` (`u32`, default `100`, `0` = whole lists, otherwise 1–1000: reject anything
   above at start-up like the other range checks) and `[ui] paged_lists` (`"admin"` default,
   `"all"`: the Project panels of slice E as well). Both go to `Prefs` (the client needs them to
   pick the toolbar) and are read on the server through `cfg()`.
2. **Model** (`model.rs`, DTOs as AGENTS.md §4):
   - `ListQuery { marker: Option<String>, field: Option<String>, value: Option<String>,
     sort: Option<String>, desc: bool }`, flat on purpose: server functions use `GetUrl`, which
     encodes arguments with `serde_qs`, where tuples encode badly. `field` and `sort` are
     neutral keys (`name`, `project`, `host`…), not API parameter names.
   - `Page<T> { rows: Vec<T>, next: Option<String>, count: Option<u64>, paged: bool }`: `next`
     is the marker of the following page (`None`: last page); `count` the total when the API
     gives it cheaply (Cinder, slice B); `paged = false` when `page_size = 0` (every row,
     `next = None`), so the page shows the old toolbar.
   - `PagedList` enum (`Instances`, `Volumes`, `Snapshots`, `FloatingIps`, `Networks`,
     `Routers`, `Trunks`, `Images`, `VolumeGroups`, `GroupSnapshots`) with
     `fn filters(self) -> &'static [(&'static str, FilterKind)]` (neutral key, how the value is
     picked) and `fn sorts(self) -> &'static [&'static str]` (neutral keys sortable on the
     server). `FilterKind::{Text, Project, Choice(&'static [&'static str])}`: `Project` is a
     picker over `ChoiceSet::AllProjects` sending the ID; `Choice` a `<select>` of API values
     (statuses, visibility). No `K` in `model.rs`: the client maps neutral keys to labels
     (`i18n::filter_label(key) -> K`, both languages).
3. **Query building, pure** (new `server/paging.rs`, `//!` header: "pure query building for
   paged lists; GETs only, through `fetch`"):
   `pub fn params(list: PagedList, q: &ListQuery, limit: u32) -> Result<Vec<(&'static str,
   String)>, AppError>`. It validates first: `marker` with `model::check_id` (it comes from
   the URL); `field` and `sort` must be in `list.filters()` / `list.sorts()`, else
   `AppError::invalid`; `value` at most 255 characters, no control characters, trimmed, empty
   means no filter. Then maps per service:

   | List          | Fixed parameters                       | Neutral filter → API parameter                                                                                                    | Sort                       |
   | ------------- | -------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------- | -------------------------- |
   | Instances     | `all_tenants=true`                     | `name`→`name` (Nova regex: substring), `project`→`project_id`, `host`→`host`, `status`→`status`, `ip`→`ip`, `ip6`→`ip6`, `flavor`→`flavor` (ID), `image`→`image` (ID), `zone`→`availability_zone` | `sort_key`/`sort_dir`; `name`→`display_name`, `created`→`created_at`, `host`→`host`, `status`→`vm_state` |
   | Volumes       | `all_tenants=true`                     | `name`→`name~` (volume 3.34: *like*), `project`→`project_id`, `host`→`host`, `status`→`status`, `bootable`→`bootable`, `zone`→`availability_zone` | `sort=<key>:<dir>`; `name`, `size`, `created_at`, `status` |
   | Snapshots     | `all_tenants=true`                     | `name`→`name~`, `project`→`project_id`, `status`→`status`, `volume`→`volume_id`                                                 | as Volumes                 |
   | Floating IPs  | —                                      | `project`→`project_id`, `address`→`floating_ip_address`, `fixed`→`fixed_ip_address`, `network`→`floating_network_id`, `router`→`router_id`, `status`→`status` | `sort_key`/`sort_dir`      |
   | Networks      | —                                      | `name`→`name` (exact), `project`→`project_id`, `status`→`status`, `shared`→`shared`, `external`→`router:external`               | `sort_key`/`sort_dir`      |
   | Routers       | —                                      | `name`, `project`→`project_id`, `status`                                                                                          | `sort_key`/`sort_dir`      |
   | Trunks        | —                                      | `name`, `project`→`project_id`, `status`, `port`→`port_id`                                                                        | `sort_key`/`sort_dir`      |
   | Images        | —                                      | `name` (exact), `project`→`owner`, `visibility`, `status`, `disk_format`                                                          | `sort_key`/`sort_dir`      |
   | Groups, Group Snapshots | `all_tenants=true`           | `project`→`project_id`, `status`                                                                                                  | `sort=<key>:<dir>`         |

   Plus `limit=<page_size + 1>` (the extra row only says whether there is a *Next*) and
   `marker`. Neutron and Glance take `name` as an exact match, Nova as a regex, Cinder `name~`
   as *like*: the filter bar's placeholder says *exact name* where it is exact. Verify on
   ttcp-dev (GET only) that Cinder's admin `host` filter and Nova's `ip6` work before keeping
   them; drop a filter that the cloud ignores rather than showing a filter that does nothing.
   `pub fn cut(rows: Vec<Value>, page_size: usize) -> (Vec<Value>, Option<String>)`: keeps
   `page_size` rows and returns the last kept row's `id` as `next` when there were more.
4. **One page per request** (`fetch.rs`, next to `list_where!`): `async fn page_raw(os,
   list, q, page_size) -> R<(Vec<Value>, Option<String>, Option<u64>)>` sends one raw
   `actions::JsonRequest::get(service, path)` with `.param(…)` for each pair from
   `paging::params` (the SDK builders lack Cinder's filters, so all lists use the raw request),
   through `get_json` (counted, GET-only assertion), then takes the list from the body
   (`servers`, `volumes`, `snapshots`, `floatingips`, `networks`, `routers`, `trunks`, `images`,
   `groups`, `group_snapshots`) and runs `paging::cut`. Paths and headers: Nova
   `servers/detail` with `compute_mv()`; Cinder `volumes/detail`, `snapshots/detail` with
   `volume 3.45` when `needs` says the cloud has it (`count`, and `name~` from 3.34), else
   `volume 3.34` or no header (and then no `name` filter: `params` gets the capabilities, or
   the list hides that field); groups at `GROUP_PROJECT_MICROVERSION`. With `page_size = 0`
   it calls today's `list_where!` (`Pagination::All`) instead, so nothing changes.
5. **Lookups bounded by the page** (`fetch.rs`): the mappers already take slices of raw
   lookups, so give them only what the page references.
   - `images_by_ids(os, ids)`: Glance `images?id=in:<a>,<b>…`, one GET per 50 IDs.
   - `boot_volumes(os, servers)`: `volumes/{id}` through `Bounded` (`FAN_OUT`) only for rows
     booted from a volume (`image` empty); add a pure `mapping::boot_volume_ids(servers)` next
     to `boot_volume` and test it.
   - `project_names` stays (one Keystone list).
   - Admin › Instances then costs: servers page + project names + images by ID + the boot
     volumes on the page; no `volumes/detail?all_tenants`, no full image list.
6. **API** (`api.rs`): `list_admin_instances(q: ListQuery) -> Result<Timed<Page<Owned<Instance>>>,
   AppError>`, still `require_admin` first. `fetch::admin_instances(os, q, page_size)`.
7. **UI** (new `components/pager.rs`, `//!` header):
   - `use_list_query() -> Memo<ListQuery>` from `use_query_map` (`marker`, `f`, `q`, `sort`,
     `dir`), and `fn href(q: &ListQuery) -> String` (pure, tested) to build links.
   - `<FilterBar list=PagedList::… />`: field `<select>` (labels from `filter_label`), then a
     text box, a project `Combo` (`ChoiceSet::AllProjects`) or a `<select>` by `FilterKind`;
     Enter or *Filter* navigates to the query with the new field/value and no marker; *Clear*
     drops them. Changing filter or sort clears the marker stack.
   - `<Pager next=… shown=n count=… stack=…/>` under the toolbar count: *Prev* / *First page*,
     *Next* (disabled when `next` is `None`), and the range "Items 101–200" (from the stack depth
     × page size; "100 items on this page" when the depth is unknown after a deep link;
     "of 322" with `count`). i18n keys in both languages.
   - `DataTable` (`components/table.rs`): a new optional prop `server: Option<ServerTable>`;
     with it the client filter box is not drawn (the filter bar goes in `extra`), the count reads
     from the pager, and columns whose header maps to a sortable neutral key (slice D) sort on
     the server. Everything else in `DataTable` stays as it is. Keep the logic in pure helpers
     with tests, like `visible_rows`.
   - `AdminInstancesPage`: stop using `admin_list!` for it; `Resource::new(move ||
     (query.get(), data_version()), |(q, _)| list_admin_instances(q))`; when `page.paged` is
     false render exactly today's table. Bulk actions and *Select all* act on the page's rows
     (`retain_present` already drops picks from other pages).
8. **Tests** (pure, next to the code): `params` per list with exact pairs (incl. `limit=101`,
   unknown field / sort refused, a marker with `/` refused, empty value dropped, Cinder
   `sort=name:desc`, Neutron `sort_key`+`sort_dir`); `cut` with 0, `page_size` and
   `page_size + 1` rows; `pager::href` round trip; `boot_volume_ids`; settings defaults and the
   1000 cap; `page_size = 0` takes the old path.
9. **Measure** on ttcp-dev (GET only, dry-run config) with `page_size = 50` (186 instances: four
   pages): time and calls per page against today's ≈3 s; *Next* / *Prev*; a project and a host
   filter; `read_network_requests` shows `limit=51` and no `volumes/detail?all_tenants`. Record
   the numbers here.

**Slice B: Volumes, Snapshots, Floating IPs.** Same pattern. Volumes: attached servers by ID
(`servers/{id}` through `Bounded`, distinct IDs on the page; a 404 leaves the ID) instead of
`all_servers_brief`; `count` from `with_count=true` (volume 3.45) shown as "of N". Snapshots:
their volumes by ID (`volumes/{id}`, bounded) for name and host, instead of every project's
volumes. Floating IPs: networks with one `networks?id=…&id=…` GET (Neutron repeats a filter
for *any of*), servers by ID from `port_details.device_id`. Measure each before and after.

**Slice C: Networks, Routers, Trunks, Images, Groups, Group Snapshots.** Networks: subnets with
`subnets?network_id=…` for the page's networks; the DHCP-agent counts stay as they are (one
call per agent). Routers: external networks by `id=…`. Trunks: parent ports by `ports?id=…`
(also drops the "every port" call). Images: no lookups. Groups and group snapshots: types stay
(small lists).

**Slice D: server-side sort and *Count all*.** Column headers whose neutral key is in
`list.sorts()` set `sort`/`dir` in the URL (and clear the marker stack); other columns keep
sorting the current page on the client, with a `title` saying so. *Count all* (lists without a
cheap count): a link that calls `count_admin(list, field, value)` on demand, never before the
table shows: Nova `servers?all_tenants` brief, Neutron with `fields=id`, Glance `images` with
the same filter, all `Pagination::All`; the result replaces the link.

**Slice E: Project panels (`paged_lists = "all"`).** The big Project panels (Instances, Volumes,
Snapshots, Floating IPs, Images, Networks, Routers, Ports) take `ListQuery` the same way, with
`params` variants that keep each panel's project scoping (`tenant_id` filters, AGENTS.md §6) and
no `all_tenants`; `list_page!` in `pages/lists.rs` gets the paged branch. With `"admin"` they
stay whole. Measure Project › Instances on the production cloud's size class in dry-run.

## 89. Admin dashboard refinements

> 🔗 **Issue:** [#11]
>
> ✅ **Done** (2026-11-10). Bullets 5, 6 and 7 on 2026-11-08, the rest on 2026-11-10; bullet 10
> was already built and is left as it is (below). `[admin] filter_first` stays, off by
> default; the user doesn't want it on. **5:** a multi field (`dialog.rs`, `Kind::Multi`) keeps
> the values that were ticked when the dialog opened but are missing from its set as rows of their own,
> labelled by ID (`with_unknown`, test `multi_keeps_selected_values_missing_from_the_set`):
> *Modify Access* on a flavor shared with a deleted project shows that ID ticked, and unticking
> it removes it.
> **6:** `AllAssociablePorts` choices are keyed by `model::associable_port_key(project, pool)`, one
> per pool that reaches the port; `FloatingIpRow.pool_id` is new and the admin *Associate* dialog
> asks for the owner's ports its pool reaches. With `[network] fip_topology_check` (default on)
> the fetch also lists every project's routers, and `mapping::reachable_subnets_by_pool` keeps
> the subnets a router with its gateway on that pool has an interface on (Horizon's
> `_get_reachable_subnets`, subnet-level); with it off, every external network reaches every
> port (`PoolReach::Every`, one `networks?router:external` call). HA routers' interfaces
> (`network:ha_router_replicated_interface`) now count, in the Project check too
> (`is_router_interface`). Test `admin_associate_offers_the_ports_the_pool_reaches`. **7:**
> `fetch::dhcp_agent_counts` returns no counts when the cloud has no *DHCP agent* (OVN still
> advertises `dhcp_agent_scheduler`), and `AdminNetworksPage` drops the column when no row has a
> count (`drop_empty_dhcp_col`, test `dhcp_agents_column_only_with_counts`); a failed count hides
> it too. Both clippy runs clean, 572 tests pass. Checked in Brave on ttcp-dev (2026-11-10,
> nothing submitted): **5** *Modify Access* on `test-vms` lists 140 projects, the extra one a
> deleted project shown by its ID and ticked ("1 selected"); the other private flavors show
> none. **6** the server returned 64 choices under 18 project/pool keys; 80.80.80.116 (PROYECTO
> QA CC 001 AUTOGEST, `public-dummy-alh1`) offers `qaimagennewwin01: 10.10.0.42`, and pokemon's
> 80.80.80.242 on the same pool offers none, rightly: pokemon's free instance ports sit behind
> its gateways on two other pools, and poke-gw-4 reaches none of them. **7** Admin › Networks
> has no *DHCP Agents* column on this OVN cloud.
>
> 2026-11-10, checked in Brave on ttcp-dev (nothing submitted):
>
> - **1** Item 85's fixes, as intended: admin *Create Network* and *Create Router* show *Select
>   a project* and no zone hints (no zones here); *Create RBAC Policy* its placeholders and
>   help; *Live Migrate* offers 5 hosts, not the instance's own; *Migrate Volume* shows the
>   current pool and offers the other two; the 3 protected images have no *Delete Image* and
>   a disabled checkbox (28 others both). Admin › Overview against Horizon's *Usage Overview*
>   for 2026-11-09 → 2026-11-10: the same 54 projects, VCPUs, disk and RAM equal row by row,
>   the hours ahead by the same 0.0104 h per VCPU everywhere (Moonlight read ~37 s later).
>   One difference, fixed: Horizon writes a project Keystone no longer has as
>   `<id> (Deleted)`; `ProjectUsage.deleted` (set only when Keystone named other projects,
>   so a failed lookup marks none) adds `K::DeletedSuffix` in the table and `(Deleted)` in
>   the CSV (tests `tenant_usages_merge_pages_and_name_projects`,
>   `global_usage_totals_every_project_and_csv_has_a_line_each`). Seen after the
>   reload: `dc87707b… (Deleted)` in the table and the CSV.
> - **2** `fetch::admin_rbac_policies` also names `address_scope`, `subnetpool` and
>   `address_group` objects, each list read only when a policy uses that type (test
>   `rbac_policies_name_projects_networks_and_the_wildcard`). Horizon's *Create RBAC Policy*
>   offers only networks and QoS policies, as Moonlight's: no new pickers. ttcp-dev has only
>   network and QoS policies (41, still 4 API calls).
> - **3** Admin *Edit Router* (`ops::edit_router_item(.., admin)`) adds *Router Type* (with
>   `dvr`) and *High Availability* (with `l3-ha`) when Neutron returns the router's
>   `distributed` / `ha` (`RouterRow`, admins only), each with "only while down" help; a
>   change on a router that is up is refused in the dialog (Neutron checks the stored state,
>   so unticking *Enable Admin State* in the same save isn't enough). `RouterUpdate` sends
>   `distributed` / `ha` only when they change (dry-run test `ports_routers_and_interfaces`,
>   dialog test `admin_edit_router_changes_type_and_ha_only_while_down`). ttcp-dev has
>   `l3-ha` but no `dvr`: the dialog shows *High Availability* only, as admin *Create Router*.
> - **8** Admin › Images › *Create Image* (`ops::admin_create_image_dialog`): Project's form
>   plus a *Project* picker (`ChoiceSet::AllProjects`, empty = the session's), sent as
>   Glance's `owner` (`ImageSpec.owner`; dry-run test `image_create_records_then_imports_the_url`,
>   dialog test `admin_create_image_picks_the_owner`). Opened on ttcp-dev, not submitted.
>
> - **4** Metadata Definitions › a namespace (`/admin/metadata_defs/{namespace}`,
>   `pages/admin.rs::MetadefDetailPage`; the list's *Name* links to it), Horizon's two tabs:
>   *Overview* (display name, namespace, description, public, protected, created, updated;
>   the resource types with prefix and properties target) and *Contents* (properties: name,
>   title, type, default, allowed values, description; objects with their properties'
>   names; the definition's JSON, collapsed). The header has the row's menu. Data:
>   `api::get_metadef_namespace` (admins) → `fetch::metadef_namespace`, one raw
>   `GET metadefs/namespaces/{ns}` (name checked by `fetch::plain_namespace`, shared with
>   `metadata_options`) → `mapping::metadef_namespace_detail` → `MetadefNamespaceDetail`
>   (test `metadef_namespace_detail_lists_properties_objects_and_associations`; nav test: the
>   detail is under System › Metadata Definitions and the Glance gate). *Update
>   Associations* has a *Prefixes* key/value field (resource type → prefix, prefilled from the
>   list's new `MetadefNamespace.prefixes`); a changed prefix removes and re-adds the
>   association (Glance has no update), so `MetadefNamespaceSetTypes` now sends removals
>   first and a `prefix` with each addition (dry-run test
>   `metadata_definitions_import_edit_associate_and_delete`, dialog test
>   `metadef_menu_hides_delete_when_protected_and_sends_association_changes`). Checked on
>   ttcp-dev: `OS::Compute::LibvirtImage` has 16 properties and no objects, as Horizon's
>   page; CPU Pinning shows its three associations with `hw_`, `hw_`, `hw:`, and *Update
>   Associations* opens with them (cancelled).
>
> - **9** A new `[admin]` section (`prefs::AdminPrefs`, read and checked in `settings.rs`,
>   documented in `CONFIGURATION.md` and `moonlight.conf.example`). `flavor_edit` (default
>   `false`, Horizon's `ENABLE_FLAVOR_EDIT`) puts *Edit Flavor* first in a flavor's menu
>   (`ops::admin_flavor_menu`): *Create Flavor*'s two steps prefilled, without the ID;
>   saving is `OsAction::FlavorReplace`, Horizon's `UpdateFlavor`: `DELETE /flavors/{id}`,
>   `POST /flavors` with the same ID, its extra specs, then `addTenantAccess`. The create
>   request and the extra specs are checked before the delete (`actions::flavor_request`,
>   shared with *Create Flavor*), so a refused value leaves the flavor as it was. Tests: dry
>   run in `flavors_are_created_private_for_projects_and_edited_like_horizon`, dialog
>   `edit_flavor_only_when_enabled_and_recreates_with_the_same_id`. `filter_first` (default
>   `[]`, Horizon's `FILTER_DATA_FIRST`) names paged Admin lists (`PagedList::KEYS`:
>   `instances`, `volumes`, …) that answer with an empty page and no OpenStack call until the
>   query has a filter (`api::waits_for_filter`, `Page.needs_filter`); the table says why
>   (`pager::filter_bar`, `K::FilterFirstNote`). Only for paged lists: with `page_size = 0`
>   the whole list loads and is searched in the browser. Settings test
>   `admin_section_is_horizons_flavor_edit_and_filter_first`. Checked on ttcp-dev with a
>   temporary `~/.moonlight/moonlight.conf.d/` file (`filter_first = ["instances"]`): Admin ›
>   Instances shows the note and *0 API*; `?f=name&q=prueba2` lists it (2 API). With
>   `flavor_edit = true`, *Edit Flavor* didn't show at first: the settings reach the browser
>   in an `Effect` after the server-rendered table built its menus with the defaults, and
>   `dialog::prefs()` reads them untracked. Fixed with `dialog::prefs_tracked()` (the menu is
>   rebuilt once they arrive). Then on `test-vms`: *Edit Flavor* first in the menu; the
>   dialog shows the ID and the re-creation warning, prefilled 3 VCPUs, 5000 MB, 10 GB, 0, 0,
>   1; *Flavor Access* has its one project ticked (the deleted `99c95913…` of bullet 5, which
>   a save would add back, as Horizon's would). Cancelled; the temporary file is removed.
> - **10** Already built: `fetch::admin_resource_providers` reads each host's first GPU's
>   traits, and the host's other GPUs only when that one has a `CUSTOM_*` trait. ttcp-dev now
>   has vGPU types (`CUSTOM_NVIDIA_H100_47C`, `CUSTOM_NVIDIA_L4_24Q`…), so every GPU is
>   read: *Resource Provider* took 520 calls, 1.42 s (6 hosts, 169 GPUs: 1 + 2 × 175 + 169).
>   Reading one GPU per host (6 instead of 169) would assume one vGPU type per host; not done.
>
> Both clippy runs clean, 579 tests pass.

**Goal.** Close the gaps item 85 left in the Admin dashboard, found by reading Horizon and the
browser pass on ttcp-dev (2026-11-01). None blocks daily use; each is a place where Horizon shows
or offers a bit more:

1. **Recheck and Overview against Horizon.** See item 85's last fixes in the browser (admin
   *Create Network* / *Create Router* placeholders and hidden zone hints, *Create RBAC Policy*,
   *Live Migrate* and *Migrate Volume* without the current host / pool, protected images).
   Compare Admin › Overview's per-project numbers (VCPUs, disk, RAM, hours) and the CSV with
   Horizon's *Usage Overview* for the same month. Not done in item 85: the session expired and
   Horizon needs the user's sign-in.
2. **RBAC object names.** Objects other than networks, QoS policies and security groups (address
   scopes, subnet pools, address groups) show their ID in the *Object* column and pickers.
3. **Admin Edit Router.** Admin's *Edit Router* is Project's: no *Router Type* (distributed) or
   *High Availability* changes. Neutron allows them only with the router down, so the dialog
   says so, and they need the `dvr` / `l3-ha` extensions (`needs::…`).
4. **Metadata Definitions.** The rows are not clickable: there is no namespace detail view.
   As in Horizon (`/admin/metadata_defs/<namespace>/detail`), the *Name* links to a page with
   two tabs: *Overview* (display name, namespace, description, public, protected, created and
   updated, and the associated resource types with their prefix and properties target) and
   *Contents* (the namespace's properties and objects, Horizon shows the definition's JSON).
   The row menu stays the same and the detail header offers it too. Separately, *Update
   Associations* can't set the per-resource-type prefix.
5. **Flavor Modify Access with deleted projects.** A flavor whose access list names a project
   that no longer exists says *1 selected* but shows nothing ticked, and saving silently drops
   it. Show unknown selected IDs as their own rows (ID as label), as the multi-select does for
   unknown values elsewhere.
6. **Admin Associate ports.** Horizon offers only the ports whose network reaches the floating
   IP's pool through a router; Moonlight lists every instance port of the owner, so Neutron
   may refuse the association. Filter by router reachability (the owner's routers with that
   external gateway, and their subnets).
7. **DHCP Agents column on OVN.** Networks' *DHCP Agents* is 0 everywhere on OVN clouds, which
   have no DHCP agents; hide the column when the cloud has no agent of type *DHCP agent*.
8. **Admin Create Image.** Horizon's Admin › Images has *Create Image*; Moonlight's admin list
   has none (Project's exists: reuse it, with a project picker for the owner).
9. **Horizon settings not built:** `ENABLE_FLAVOR_EDIT` (an *Edit Flavor* that deletes and
   re-creates, as Horizon) and `FILTER_DATA_FIRST` (an empty admin table until a filter is
   given; with item 88's server filters).
10. **Resource Provider load:** optionally read the traits of one GPU per host only (6 calls
    instead of 199 on ttcp-dev; assumes one vGPU profile per host).

**Implementation.** Independent bullets, each S, in this order of use: 5 and 6 (they can lose or
refuse a user's change), 1, 7, 2, 3, 8, then 4, 9 and 10.

- 1: browser only (the user signs in to Horizon; GET only, AGENTS.md §1.4); fix
  `model::ProjectUsage` / `mapping::tenant_usages` if numbers differ.
- 2: `mapping` / `fetch::admin_rbac` look up names of the other object types (`address-scopes`,
  `subnetpools`, `address-groups`, each `soft()`), and `ChoiceSet`s for their pickers.
- 3: new `OsAction` fields on the admin router update (`distributed`, `ha`), with a dry-run test;
  `ops.rs` admin router items; gate on the extensions.
- 4: route `metadata_defs/:id` in `app.rs` (under `/admin`) to a new `MetadefDetailPage` in
  `pages/admin.rs`, shaped like `heat_catalog::ResourceTypeDetailPage` (`DetailHeader` with
  `ops::metadef_items` as its menu, `Tabs` as `identity.rs`'s detail pages, `Card` / `Kv` for
  the overview). In `metadef_columns` the *Name* cell becomes a `link` to
  `/admin/metadata_defs/{namespace}`. Data: a server fn `get_metadef_namespace(id)` in `api.rs`
  (admin, like `list_metadef_namespaces`) calling a new `fetch::metadef_namespace`, one raw
  `GET metadefs/namespaces/{namespace}` (the call `fetch::metadata_options` already makes,
  without `resource_type`; reuse its check on the name's characters) and a
  `mapping::metadef_namespace_detail` into a new `model::MetadefNamespaceDetail`: the list
  fields, `created_at` / `updated_at`, `resource_type_associations` (name, `prefix`,
  `properties_target`), properties (name, title, type, description, default, enum) and objects
  (name, description, their properties), plus the pretty JSON for a collapsed *Raw* block as
  the resource type page has. Contents as two `DataTable`s (properties; objects with their
  property names). Mapping test with a Glance fixture (`OS::Compute::Watchdog` has properties,
  `OS::Software::DBMS` objects); nav test that the detail is under the Glance gate.
  Prefixes in associations: `MetadefResourceTypes` choices with a `prefix` (the `prefix` field of
  the association body), with a dry-run test.
- 5: `dialog.rs` multi field: selected values missing from the loaded set become extra choices
  labelled by ID (test in `dialog.rs`).
- 6: a new `ChoiceSet` (or a filter on `AllAssociablePorts`) keyed by the floating IP's network;
  reachability from the owner's routers' gateways and interfaces, as Horizon's
  `FloatingIpManager._get_reachable_subnets`.
- 7: `pages/admin.rs` networks columns read the agent list (already fetched for System
  Information) or a `has_dhcp_agents` flag in the admin network fetch.
- 8: `ops.rs` image create dialog with an owner `project_id` field (`ChoiceSet::AllProjects`,
  placeholder, as admin *Create Network*).
- 9: `[admin]` settings in `server/settings.rs`, documented in `CONFIGURATION.md` and
  `moonlight.conf.example`.
- 10: `fetch.rs` Resource Provider tab, one trait read per host.

Tests next to each change; browser check on ttcp-dev with dialogs opened, never submitted.

## 90. Volume Backups leftovers

> 🔗 **Issue:** [#12]

**Goal.** Finish what item 5's slice 5 left out of the `backup` plugin (Volumes › Backups), none
of which Horizon's Project panel needs for daily use:

1. **Back up from a snapshot.** `OsAction::BackupCreate` already takes `snapshot_id` (dry-run
   tested); the UI never sets it. Add a *Snapshot* select to *Create Volume Backup* (new
   `ChoiceSet` of the chosen volume's snapshots via `Source::Of`, as the instance ports do) and
   a *Create Backup* entry in the snapshot menu (`ops::snapshot_items`).
2. **Metadata and availability zone.** `create_351` accepts `metadata` (volume 3.43) and
   `availability_zone` (3.51): gate both with `needs` constants and add the fields; show them
   on `BackupDetailPage` (`BackupRow` needs `metadata`).
3. **Export / import records** (`backup::export_record`, `import_record`), admin-oriented:
   *Export Record* shows the two strings (`backup_service`, `backup_url`, as a secret-style
   dialog) and *Import Record* takes them. Ask before building: Horizon has neither.
4. **Admin › Backups.** Horizon's admin dashboard has no Backups panel; `all_tenants=true` would
   give one, with *Reset Status* (`os_reset_status`) and *Force Delete* (`os_force_delete`).
   Same `backup` plugin; filter nothing, show the project.
5. **Verify in a browser** on a cloud that runs `cinder-backup` (ttcp-dev does not, and
   `moonlight.conf` leaves the plugin off): list, detail, and each dialog in dry-run, polling
   while `creating` / `restoring`.

**Implementation.** Follow AGENTS.md's recipes: model in `model.rs`, mapper in `mapping.rs`,
GETs in `fetch.rs::backups` / `backup`, writes in `actions.rs` (typed endpoints under
`block_storage::v3::backup`) with a dry-run test per body, dialogs in `ops.rs`
(`backup_form`, `backup_items`), i18n in both languages. Everything stays behind
`needs::BACKUP` / `Plugin::Backup`. Open question: whether items 3 and 4 are worth building at
all.

## 91. Scheduler Hints step in Launch Instance

> 🔗 **Issue:** [#13]

**Goal.** Horizon's *Launch Instance* has a *Scheduler Hints* step when
`LAUNCH_INSTANCE_DEFAULTS["enable_scheduler_hints"]` is on: the user picks hints from a
catalog (`OS::Nova::...` metadata definitions with the `scheduler_hints` property target) and
sets their values (`same_host`, `different_host`, `query`, `build_near_host_ip`…), and Nova
gets them as `os:scheduler_hints`. Moonlight sends only the server group hint today.

**Implementation.**

1. Setting `[launch] enable_scheduler_hints` (default `false`, as Horizon), in
   `server/settings.rs`, `CONFIGURATION.md` and `moonlight.conf.example`; served with the other
   launch preferences (`prefs.rs`), so the step is absent when off.
2. A `scheduler_hints: Vec<(String, String)>` in `LaunchSpec` (`model.rs`), validated like
   metadata (`validate_metadata`: trimmed, no empty or repeated keys). Open question: values
   such as `same_host` take instance IDs; a first version can take free key/value rows
   (`Field::key_values`) and leave the catalog to a second step.
3. `actions.rs::launch` (near `OsSchedulerHintsBuilder`, where the server group is set): the SDK
   builder has typed fields for the known hints and `additional_properties` for the rest; check
   the module (`compute::v2::server::create_*`) before choosing. The server group's `group`
   hint must keep working, and a user-supplied `group` must not override it.
4. Dialog step in `ops.rs` (`launch_instance`, after *Server Groups*), i18n in both languages.
5. Tests: a dry-run test asserting `os:scheduler_hints` with a group plus extra hints; a dialog
   test for the step's presence only when the setting is on.

## 92. Heat Template Generator

> 🔗 **Issue:** [#14]
>
> ✅ **Done** (2026-11-10). Slice 1 (model and form) and slice 2 (the canvas), checked in the
> browser on desktop, phone width with touch, and in Spanish.
>
> *Orchestration › Template Generator* (`/project/template_generator`, `pages/template_generator.rs`,
> panel after *Template Versions*, `needs::ORCHESTRATION` like the rest of the group; *Resource
> Types* links to it). Reads only: the type list, the template versions and each type's schema
> (`get_resource_type`, once per type in the draft); nothing is sent to Heat from the page.
>
> - Palette: Horizon's 18 generator types, by service, with heat-dashboard's own SVG icons
>   (`components/hot_icons.rs`, see slice 2; `TypeIcon`), less the types this Heat doesn't
>   list. *Other type…* (a `Combo`) adds any of the cloud's types, drawn with their initials.
> - Each resource's form comes from its type's schema: required properties first, then
>   *Show all properties*. `TypeProperty` gained `allowed` (select) and `custom`
>   (`custom_constraint`), tested in `mapping::resource_type_schema_tables`. A string
>   property's value is typed, a `get_param`, or a `get_resource` to a draft resource of the
>   type its constraint names (`hot::constraint_types`; any resource when unconstrained);
>   `list`/`map` take JSON. Plus name (rename follows every reference), `depends_on`,
>   parameters and outputs (`get_attr`, attributes from the schema) as small tables.
> - The pure model is `components/hot.rs`: `Draft` → HOT YAML (own small writer: keys in
>   template order, flow style for `get_*` and lists of scalars, literal blocks for
>   `user_data`, YAML 1.1 quoting), `problems` (no resources, empty or duplicate names,
>   missing required properties, values that don't fit their type, dependency cycles through
>   `depends_on` and `get_resource`, incomplete outputs), 14 tests.
> - Live preview with the problems, *Copy*, *Download* (`data:` URL, `template.yaml`) and
>   *Launch Stack*, which opens *Launch Stack* with the template as direct input
>   (`stack_launch::hand_template`). The draft is kept in `localStorage` (web-sys `Storage`).
>
> Checked in Brave on ttcp-dev (dry-run): Net, Subnet and Server added; the subnet's `network`
> offers only the Net; renaming it to `private` rewrote `{get_resource: private}`; a `flavor`
> parameter used by the server; an output on `server_1.addresses`; no problems left, and
> *Launch Stack* opened with the same YAML (*Next* not pressed). The draft survived a reload.
> Fixed then: selects whose options load later (version, parameters, resources, attributes)
> now mark the chosen option `selected`. That last fix passed both clippy runs and the
> tests, but the browser connection dropped before it could be rechecked in the page.
>
> Slice 2, the canvas (`DraftCanvas` in the *Resources* card, on `topo_canvas::Canvas`; the
> list stays under it for the keyboard):
>
> - Icons: heat-dashboard's own SVGs (`template_generator/js/resources/os__*/os__*.svg`,
>   Apache 2.0), not draw.io's look-alikes that `heat_icons.rs` keeps for the stack *Topology*.
>   `scripts/gen_hot_icons.py <heat-dashboard checkout>` writes `components/hot_icons.rs`
>   (markup per type, inserted with `inner_html`; black → `currentColor`, white → classes
>   `bg-f`/`bg-s`), so CSS colours them: accent, or gray while the resource has missing or bad
>   properties (Horizon's gray until edited). Other types keep their initials in a ring.
> - Nodes at `DraftResource.pos` (`Draft::add` takes the first free cell of a 130-unit grid,
>   6 to a row; `Draft::positions` places drafts saved without one). Drag a node to move it
>   (committed on release); drag a palette type onto the canvas (HTML drag and drop, web-sys
>   `DragEvent`/`DataTransfer`) or click it. Pan and zoom are the shared canvas'.
> - Links: drag a node's + handle onto another. `Draft::link_choices` applies the only
>   reference that fits, either way round (port → server still sets the server's
>   `networks[].port`), falls back to `depends_on`, or asks in a small menu. Choices come from
>   `link_options`: string properties whose `custom_constraint` names the target's type (or,
>   unconstrained, whose name contains it: `floatingip_id`), then the list items of
>   `hot::NESTED` (server `networks[].port/network/subnet/floating_ip`,
>   `block_device_mapping_v2[].volume_id`, `security_groups[]`; port `fixed_ips[].subnet`,
>   `security_groups[]`), then `depends_on`.
> - One arrow per pair (`edge_pairs`, labels joined, dashed when only `depends_on`); clicking it
>   offers *Remove link* (`Draft::unlink`). `get_resource` inside `list`/`map` JSON now counts
>   everywhere: edges, `needs` and so cycles, `rename` (rewrites the JSON, keys re-sorted by
>   serde_json) and `remove` (drops the items that point at it; an emptied list is unset).
> - Tests: 6 new in `hot` (edges inside lists, link options, link choices, unlink/rename/remove
>   in lists, grid cells, pairs and hit testing) and `hot_icons::every_palette_type_has_an_icon`.
>   Both clippy runs clean, 569 tests pass.
>
> Browser pass (2026-11-10, Brave on ttcp-dev, nothing sent to Heat): the `selected` fix holds
> after a reload (version, parameter type, output resource and attribute). Found and fixed:
>
> - **The canvas had no usable `viewBox`.** `topo_canvas::Canvas` measured its `<svg>` before
>   layout (0 × 0), so the first view was `0 0 0 0`; the browser ignores that and draws in raw
>   units, so it *looked* right, but `to_world` mapped every pointer wrong: linking by the +
>   handle never found the target, drops and moves landed elsewhere, and a wheel zoom turned it
>   into `-104 NaN 104 NaN` (`zoom` computed `h = w · 0 / 0`). Moves then saved `y` = `NODE_R`
>   for every node (NaN clamped by `max`). Now a 0 × 0 box is measured again on the next frame
>   (`request_animation_frame`), `zoom` leaves an empty view alone (test
>   `zoom_leaves_an_empty_view_alone`), and `to_world` drops non-finite points. *Network
>   Topology* shares the canvas and still opens at actual size.
> - **Two links between the same nodes, one each way** (a `depends_on` against a
>   `get_resource`) were drawn on the same line, labels on top of each other. `hot::edge_place`
>   moves each `EDGE_GAP` to its own right, with its label further out on that side
>   (`text-anchor` start/end beside a rather vertical line); test
>   `edges_both_ways_are_drawn_apart`. Labels are drawn after the nodes, so a short edge's
>   label is no longer hidden by them.
>
> Then checked: adding from the palette (a Port, gray until `network` is set; while selected the
> selection ring makes it look blue), linking port → net by the handle (sets `network`, the
> problem goes away), a `depends_on` link the other way (the cycle is reported), *Remove link*,
> and moving nodes (they land where dropped). Both clippy runs clean, 574 tests pass.
>
> Phone and touch (2026-11-10, Brave emulating 390 × 844 with touch, real touch input through
> DevTools' `Input.dispatchTouchEvent`):
>
> - The canvases use pointer events instead of mouse events: `topo_canvas::Canvas` (pan; a
>   second finger is ignored, `is_primary`) and the generator's nodes, + handle and edges.
>   *Network Topology* and the stack *Topology* pan by finger too. The handle has a
>   finger-sized transparent target (`tg-handle-hit`, r = 16) around the visible one. Checked:
>   a swipe on the empty canvas pans it by the swipe's length; dragging port_1 moves it by
>   exactly the drag and doesn't pan; tapping selects it; dragging its handle onto server_1
>   opens *Link as* (cancelled).
> - The first view on a phone was the whole drawing at a third of its size: the canvas is
>   laid out several frames after its `Effect` here, so the one-frame re-measure still saw
>   0 × 0. It now retries each frame until the box has a size (up to 60 frames,
>   `topo_canvas::after_layout`), and opens at actual size (`0 0 332 520`), panned for the rest.
> - The layout is one column below 760 px with no horizontal page scroll; the parameter and
>   output tables scroll in their own `table-wrap`.
> - *Link as* offered `server_1.software_config_transport → port_1`: unconstrained properties
>   matched any name *containing* the type's. Now the name must be the type's, `_id` or not
>   (`hot::names_type`: `port`, `port_id`, `floatingip_id`), tested in
>   `drawing_a_link_offers_what_fits_the_target`.
>
> Both clippy runs clean, 574 tests pass.
>
> Last checks (2026-11-10): in Spanish the whole page is translated (the palette keeps Heat's
> type names, as Horizon); every string is a `K::` key, the only literals are `×`, `-` and `*`.
> Palette drag-and-drop with a real mouse (DevTools' drag interception: `mousePressed` on
> *Volume*, Chrome starts the HTML drag with `application/x-moonlight-heat-type`, dropped on
> the canvas): volume_1 lands within 2 px of the drop point, selected. On a phone, where HTML
> drag-and-drop isn't available, tapping a palette type adds it. Not done, a possible follow-up:
> the stack *Topology* could move to these icons too; nodes placed very close let an edge label
> cover a node's name (labels are drawn above nodes).

**Goal.** Horizon's *Orchestration › Template Generator*: a drag-and-drop canvas where the
user adds resources (from the *Resource Types* list), connects them, fills their properties and
downloads or launches the resulting HOT template. It was left out of item 62 as the largest and
least used piece, and the production Horizon shows it. Whether to build it at all is an open
question: *Launch Stack* with a template file already covers the use.

**Implementation.** Everything it needs on the server already exists from item 62: the
resource type list and the type schema (`GET /resource_types/{type}`, in `server/heat.rs` and
`fetch.rs` through `JsonRequest::orchestration`) and *Preview Stack*, which validates the
template (`POST validate`, `OsAction` through `Exec`, AGENTS.md §1.3). New work, all client
side:

1. A `pages/template_generator.rs` page under Orchestration (route in `app.rs`, a panel in
   `components/nav.rs` with `needs::ORCHESTRATION`), reached from Resource Types too.
2. A canvas: nodes per resource, edges for `get_resource` / `depends_on`. Reuse the SVG layout
   of `components/topo_layout.rs` (the Network Topology and the stack Topology tab); drag and
   drop needs pointer events through `web-sys` (mind AGENTS.md §6: disposed signals on
   `mouseleave`/`blur`, so use `try_get`/`try_set`).
3. A properties form per resource, generated from the type's schema (property type, required,
   default, constraints); parameters and outputs as small tables.
4. Output: a YAML HOT template (`heat_template_version`, parameters, resources, outputs) to
   copy, download, or send to *Launch Stack* / *Preview Stack* (`pages/stack_launch.rs`).
5. Tests: a pure function from the canvas model to the template (unit-tested, including
   `get_resource` references and a dependency cycle), and the schema-to-field mapping with
   Heat-shaped JSON.

Split in two slices when started: the pure model plus the form first, the canvas after.

## 93. Firewall (FWaaS v2): firewall groups, policies and rules

> 🔗 **Issue:** [#15]
>
> 🚧 **In progress.** All three slices are built and checked in the browser on ttcp-dev
> (2026-11-06); what is left needs a router or an instance in the project. Plugin `firewall`
> (`model::Plugin::Firewall`, `needs::FIREWALL` = plugin and `fwaas_v2`), documented in
> `CONFIGURATION.md` and `moonlight.conf.example`, and on in the repo's `moonlight.conf`.
> *Network › Firewall* (`nav.rs`) has three link tabs (`pages/firewall.rs::FirewallTabs`, CSS
> `.tabs a`): `/project/firewall` (groups, polling while `PENDING_*`),
> `/project/firewall/policies`, `/project/firewall/rules`, built with `list_page!` and its
> `above` slot (`lists.rs`). Detail pages `/project/firewall/{groups,policies,rules}/:id`: a
> group's ports resolved to their router or instance (*Remove Port* per row, *Add Port*), a
> policy's rules in evaluation order (*Remove Rule* per row, *Insert Rule*), a rule's match and
> the policies using it. Reads: `fetch::firewall_*` (raw GETs under `fwaas/`, own rows by
> `project_id` merged with `shared=true`), mappers in `mapping.rs` with 5 tests. Writes: the 12
> `OsAction::Firewall*` through `actions::fwaas` (JSON requests, `ServiceType::Network`),
> dry-run test `firewall_rules_policies_and_groups`; validation in `FirewallRuleSpec::body`
> (ports only on TCP/UDP, `22` or `8000:8080`, addresses of the rule's IP version), run by the
> dialog too. Dialogs in `ops.rs` (test `firewall_dialogs`): **no *Shared* anywhere** (it
> failed on ttcp-dev for groups, and the user dropped it for policies and rules too, so
> `FirewallRuleSpec`, `FirewallPolicyCreate` / `Update` and `FirewallGroupCreate` / `Update`
> have no `shared` field and never send it; the lists and detail pages still show Neutron's
> value). Another project's shared rows have no actions and can't be bulk-selected. In
> the *Add / Edit Rule* dialog, protocol, IP version and action share one line
> (`Field::short`), then source address and port, then destination address and port, each pair
> on its own line (`Field::new_line`, new: keeps the destination on its line when the ports are
> hidden for *Any* / ICMP). *Insert Rule* offers *At the top* or *After* each rule (Neutron's
> `insert_after`), defaulting to the end, and leaves out rules the policy has
> (`dialog::Source::Without`). Rule pickers: `firewall_rule_choices` labels a rule by name and
> gives the picker Name, Action and Protocol columns translated in the browser
> (`pick::Fmt::FwAction`, `Fmt::Protocol`; the label used to carry English `(allow, any)`).
> Ports: `ChoiceSet::FirewallPorts` (router interfaces and instance ports that no group has;
> columns Device, Type, IP Addresses and Port, `Fmt::Device`); Neutron takes the whole list, so
> *Add* / *Remove Port* send `FirewallGroupSetPorts`. *Create Firewall Group* is a two-step
> wizard: the group (name, description, ingress and egress policy with an (i) on the direction,
> admin state), then its ports (optional). Status `INACTIVE` reads *Inactive* / *Sin aplicar*,
> grey (Neutron also reports it for a group with ports but no policy, so not *No ports*); the
> group detail explains it (`K::FirewallInactiveHelp`). Neutron's `default` group and its
> `default ingress` / `default egress` policies (neutron-fwaas matches them by name) are
> protected like the `default` security group (item 34): `FirewallGroupRow` /
> `FirewallPolicyRow::is_default` and `deletable`; the group offers only *Add* / *Remove Port*
> and the policies only *Insert* / *Remove Rule* (Neutron refuses the rest:
> `FirewallGroupCannotRemoveDefault`, `FirewallDefaultObjectUpdateRestricted`), neither can be
> bulk-selected for delete, and the group detail says why (`K::FirewallDefaultGroupHelp`). The
> picker's empty *Available* table says why it is empty (`pick::available_hint`: nothing to
> choose, all selected, or the filter) instead of "Select one or more…". Found while checking
> the dialogs: closing any dialog before its choice lists loaded panicked
> (`DialogView` read the disposed `choices` signal after the await) and killed the page; it now
> uses `try_get_untracked`. **Checked in Brave** (ttcp-dev, project *admin2*, Spanish, nothing
> submitted): the three tabs with Neutron's `default` group, its two policies and four rules;
> the three detail pages; *Create Firewall Group* (both steps), *Edit Firewall Group*,
> *Add / Edit Rule* (TCP and *Any*), *Add / Edit Policy*, *Insert Rule*, *Remove Rule*; dialogs
> opened and closed at once three times with no panic; no console errors. Clippy (both builds)
> clean, 546 tests pass. The `default` protection, the *Inactive* wording and the picker's
> empty states (2026-11-06, later) pass clippy and 547 tests, and were **checked in Brave**
> the same day (*admin2*, English and Spanish, nothing submitted): the `default` group and
> both policies have their checkboxes and *Select all* disabled; the group offers only *Add
> Port* (no ports, so no *Remove Port*), each policy only *Insert* / *Remove Rule*, in the list
> and on its detail page; *Inactive* / *Sin aplicar* is a grey pill, and the group detail shows
> both explanations; *Add Port* with no ports says *There is nothing to choose from.*,
> *Add Policy* says *No matching items* for a filter that hides everything and *Every item is
> already selected.* with all four rules allocated; no console errors. **Port picker checked
> on *pokemon*** (it has routers and instances): *Add Port* and step 2 of *Create Firewall
> Group* list 9 ports (3 router interfaces, 6 instance ports) with device, type, IP and port
> name. One router interface's router is not in the project's router list (another
> project's), so its Device cell shows the router's UUID: could say *Router (another
> project)* instead. **Left**, all needing a write (not done; ask before submitting): *Add
> Port* / *Remove Port* for real and the group detail's port table with rows; what Neutron
> does with no policy in a direction (the select says *None (no filtering)*); and that an
> instance port's direction matches the (i). Use a throwaway instance's port, never
> `porygon` (the dev VM: the `default ingress` policy denies everything). Later: link a router
> or instance port's page to its group; the policy detail could explain the `default` limits
> as the group detail does.

Requested 2026-11-05. ttcp-dev has it: Neutron lists the `fwaas_v2` extension (checked that day
through `get_session_info`, project *pokemon*, user `admin2`, GET only).

**Goal.** A *Project › Network › Firewall* panel, for clouds that run FWaaS v2, with
neutron-fwaas-dashboard's three tabs: *Firewall Groups*, *Firewall Policies* and *Firewall
Rules*. The Admin side is item 94.

- *Firewall Rules*: Name (linked), Protocol (`tcp`, `udp`, `icmp`, any), Source and Destination
  IP / port, Action (`allow`, `deny`, `reject`), IP version, Enabled, Shared, and the policy that
  uses it. *Add Rule*, *Edit Rule*, *Delete Rule* (bulk).
- *Firewall Policies*: Name, the ordered rules, Audited, Shared. *Add Policy* (name,
  description, rules picked and ordered), *Edit Policy*, *Insert Rule* (before or after a rule
  already in it), *Remove Rule*, *Delete Policy*.
- *Firewall Groups*: Name, Ingress and Egress policies (linked), Ports, Status (`ACTIVE`,
  `INACTIVE`, `PENDING_CREATE` / `_UPDATE` / `_DELETE`, `ERROR`), Admin state, Shared.
  *Create Firewall Group* (name, description, ingress and egress policy, ports, admin state),
  *Edit*, *Add Port* / *Remove Port*, *Delete*.
- A detail page per group, policy and rule, cross-linked; a router or instance port's page
  could link to the group that protects it (later).

**Implementation.**

- Gating like trunks: `model::Plugin::Firewall` (`firewall` in `[plugins] enabled`, added to
  `Plugin::ALL`, documented in `CONFIGURATION.md` and `moonlight.conf.example`),
  `needs::FIREWALL = All[Plugin(Firewall), NetExt("fwaas_v2")]`, a panel in the Network group of
  `components/nav.rs` (*Firewall*, `/project/firewall`, next to `K::Trunks`), `plugin_enabled` in
  every server fn, the actions in `OsAction::plugins`.
- **Not in the SDK** (`openstack-sdk-network` 0.22.8 has no `fwaas` module): raw requests with
  `actions::JsonRequest` (`ServiceType::Network`) for writes and `fetch::get_json` for reads, as
  `fetch::trunks` does. Paths under `fwaas/`: `firewall_groups`, `firewall_policies`,
  `firewall_rules`, each filtered by `project_id` (AGENTS.md §6: Neutron returns every project's
  rows to admins). Shared policies and rules of other projects are readable too: list them
  with `shared=true` for the pickers.
- Models `FirewallGroupRow`, `FirewallPolicyRow`, `FirewallRuleRow`; pure mappers in
  `mapping.rs` tested with Neutron-shaped JSON (rule with `null` ports and IPs read as *any*,
  policy rule order kept, group ports resolved to their device: router or instance).
- Writes, one `OsAction` each with a dry-run test of the exact path and body:
  `FirewallRuleCreate` / `Update` / `Delete`, `FirewallPolicyCreate` / `Update` / `Delete`,
  `FirewallPolicyInsertRule { id, rule_id, before, after }` (`PUT
  fwaas/firewall_policies/{id}/insert_rule`), `FirewallPolicyRemoveRule` (`…/remove_rule`),
  `FirewallGroupCreate` / `Update` / `Delete` (ports are a full list in the update body, so *Add
  Port* / *Remove Port* send the new list). Validation in `model`: protocol and port ranges
  (`22`, `8000:8080`; none for `icmp` or any), CIDRs matching the IP version.
- Groups move through `PENDING_*`: the list polls while any row is busy (`list_page!`'s `busy`,
  roadmap 46).
- Ports for a group: the project's router interface ports and instance ports, not ports already
  in another group (Neutron refuses those); a new `ChoiceSet`, labelled by device name and IP.
- *Shared* is not offered (see the progress note): Moonlight never sends `shared`.
- i18n for every label, status and action, both languages. Verify on ttcp-dev: read-only first,
  then open each dialog (writes are allowed there, but do not submit unless the user asks).

**Slices.** (1) the three tabs and detail pages, read-only; (2) rules and policies writes;
(3) groups writes and ports.

**Open questions.** Whether the production cloud runs FWaaS (only ttcp-dev is known).

## 94. Admin › Network › Firewall

> 🔗 **Issue:** [#16]

Split from item 93 (2026-11-05): not for now.

**Goal.** An *Admin › Network › Firewall* panel with the same three tabs as item 93 (*Firewall
Groups*, *Firewall Policies*, *Firewall Rules*), listing every project's rows with a *Project*
column and filter, so operators can see which ports a firewall group protects and clean up
leftovers. neutron-fwaas-dashboard has no admin panel; this goes beyond Horizon.

**Implementation.**

- Reuses item 93's models, mappers, dialogs and `OsAction`s; the reads drop the `project_id`
  filter (admin token) and resolve project names with `project_names`, as the other Admin lists.
- A panel in `nav::ADMIN_NAV`'s Network group gated by `needs::ADMIN` and `needs::FIREWALL`;
  `require_admin` in its server fns.
- Paged like the other Admin lists (item 88): a `PagedList::FirewallGroups` (and policies,
  rules) with Neutron's `sort_key` / `sort_dir` and `project`, `name`, `status` filters.
- Writes: *Edit* and *Delete* across projects. Dry-run tests as in item 93.
- ***Shared* lives here only** (user's decision, 2026-11-06). The Project panel (item 93)
  never offers it, not even to admins, and never sends `shared`, so Neutron's default
  (`false`) applies on create and an edit leaves the value as it is. To add it here:
  - put `shared: Option<bool>` back on `FirewallRuleSpec` (inserted into the body only when
    `Some`), `FirewallPolicyCreate` / `Update` and `FirewallGroupCreate` / `Update`
    (`model.rs`, `actions.rs`); item 93 removed it on 2026-11-06 before it was ever committed,
    so write it again (`if let Some(sh) = shared { body.insert("shared", sh) }`). Project
    dialogs pass `None`;
  - give the dialog builders in `ops.rs` (`firewall_rule_dialog`,
    `create_firewall_policy_dialog`, `firewall_policy_items`, `create_firewall_group_dialog`,
    `firewall_group_items`) a view flag (Project / Admin), not a role check: an admin in the
    Project panel still gets no checkbox;
  - dry-run tests: Project sends no `shared`, Admin sends the checkbox's value;
  - **find out first why sharing a group failed on ttcp-dev** (item 93, 2026-11-06; the
    error wasn't recorded): Neutron's policy, or the FWaaS driver refusing shared groups. If
    the driver can't share groups, offer *Shared* only on policies and rules.

**Open question.** Whether operators need it at all, or Project's panel with the admin's own
project is enough.

## 95. *Create Image* › *File* (`direct`): a token that can only upload, not the session's

> 🔗 **Issue:** [#17]

**Goal.** With `[images] upload = direct` (item 45) the browser `PUT`s the file straight to
Glance, and to sign that request `get_image_upload_ticket` hands the page the session's
**scoped Keystone token**. Until it expires (about an hour) that token can do anything the user
can do in the project, so a malicious browser extension or an XSS bug that reads it could
delete instances, change networks, and so on. Everywhere else Moonlight keeps tokens on the
server (AGENTS.md §1.5–6); this is the one exception (§1.3). Give the page a token that can only
upload to that one image instead.

This **improves on Horizon**, which does the same as Moonlight today:
`openstack_dashboard/api/glance.py`, `ExternallyUploadedImage`, returns
`token_id = request.user.token.id` (the full session token) with `upload_url` to the Angular
client, with no restriction or shorter lifetime. Horizon has nothing like this item.

**Implementation.** Keystone application credentials with access rules (Keystone and
keystonemiddleware Train or later):

1. On `get_image_upload_ticket` (`server/upload.rs::ticket`), create an application
   credential for the session user on the current project with one access rule
   `{"service": "image", "method": "PUT", "path": "/v2/images/<id>/file"}` (the image ID
   literally, not a wildcard), `unrestricted: false`, the user's roles, a generated secret
   and `expires_at` a few minutes ahead, sized from `bytes`. Item 57 already builds this
   request: `OsAction::AppCredentialCreate(AppCredentialSpec)` with `access_rules`
   (`actions.rs`, its dry-run test), so reuse it through `Exec`.
2. Exchange it for a token (`POST /v3/auth/tokens`, method `application_credential`, `id` +
   `secret`) and return that token in `UploadTicket` instead of the session's. The secret stays
   on the server and is never logged.
3. When the upload ends (success, failure or *Cancel upload*), the dialog calls a server fn
   that deletes the credential (`OsAction::AppCredentialDelete`) and its access rule, which
   Keystone keeps per user after the credential is gone
   (`DELETE /v3/users/{user_id}/access_rules/{id}`; a new `OsAction`, with a dry-run test). The
   short `expires_at` covers a closed tab.
4. Dry-run: the ticket preview lists the credential request, the token request and the
   eventual deletes, and returns no token (as today).
5. Update AGENTS.md §1.3 (the token handed to the page becomes the restricted one) and the
   `direct` paragraph of `CONFIGURATION.md`.
6. Tests: the access rule names exactly this image's path; the secret and the token never
   reach `Debug` or logs; the delete runs on every way the upload can end.

Open questions:

- **Fallback.** Keystone may forbid users from creating application credentials (policy), or
  Glance's keystonemiddleware may not enforce access rules (it needs `service_type = image`
  in `[keystone_authtoken]`; tokens with access rules are then refused rather than let
  through). Choose between failing the upload with a clear message and falling back to the
  session token, perhaps as a setting (`[images] direct_token = restricted | session`). This
  is the user's decision.
- Whether the test cloud's Keystone and Glance support it: check once its Glance has CORS for
  `direct` (item 45).
- Cost: three or four extra Keystone calls per upload, which is negligible next to a multi-GB
  `PUT`.

## 96. Tab bars show a pointless scroll control

> ✅ **Done.** Cause confirmed in Brave on *Project › Network › Firewall*: `.tabs` had
> `overflow-x: auto`, so `overflow-y` computed to `auto`, and the tabs' `margin-bottom: -1px`
> made the content 42px tall in a 41px box (a 1px vertical scroll). `style/main.css` now gives
> `.tabs` `flex-wrap: wrap` and no `overflow`, as Horizon does (comment at the rule): the
> `-1px` underline overlap stays, but there is no scroll box. Checked with
> `getComputedStyle` (`overflow-y: visible`) on Firewall (link tabs), a network detail and
> Admin › System Information (button tabs) at 1502px, and at 360px phone width in dark and
> light theme: the Firewall tabs wrap to two rows, no horizontal page scroll. Not checked: an
> instance detail (the test project has no instances), but it uses the same class.

**Goal.** Every tab bar (`.tabs`) shows a small scroll control even when all its tabs fit, as on
*Project › Network › Firewall* (*Firewall Groups* / *Firewall Policies* / *Firewall Rules*).
Scrolling it moves the tabs by about a pixel, so it does nothing useful and looks broken. The
bar should show no scrollbar while the tabs fit, and on a narrow window still let the user
reach every tab (sideways scroll, or wrapping), with no vertical scroll ever. Horizon's tabs
(Bootstrap `nav-tabs`) wrap and never scroll.

**Implementation.** One rule fixes all of them, since every tab bar uses the same class:
the link tabs in `pages/firewall.rs` (`tab_bar`, its `TABS`), the button tabs of
`pages/details.rs::Tabs` (detail pages: volumes, networks, routers, load balancers, Admin
System Information and Defaults…) and the instance tabs in `pages/instance_detail.rs`.

- Likely cause, to confirm in the browser: `style/main.css` gives `.tabs` `overflow-x: auto`,
  which makes `overflow-y` compute to `auto` too, and its `button` / `a` children have
  `margin-bottom: -1px` so their active underline covers the bar's `border-bottom`. Each child
  then sticks out 1px below the scroll box and the bar gets a 1px vertical scroll (the
  control the user sees, with scrollbars set to always show).
- Fix: draw the bar's line without overflowing, e.g. drop `border-bottom` and the `-1px`
  margins and paint the line with `box-shadow: inset 0 -1px 0 var(--line-2)` on `.tabs`
  (the active tab's 2px border then sits over it), or add `overflow-y: hidden`. Decide
  between keeping the sideways scroll on narrow windows (hide its scrollbar with
  `scrollbar-width: thin` or none) and `flex-wrap: wrap` as Horizon does.
- Check in Brave with the macOS *Show scroll bars: Always* setting and at phone width, in
  light and dark theme, on Firewall, a volume detail and an instance detail.

## 97. Inline documentation: doc comments on every module and function, rustdoc clean

> ✅ **Done** (2026-11-14). Every module, function, method, type, constant, macro and static has
> a doc comment; rustdoc is clean in both builds and CI checks it. Comments only: no code line
> changed (`cargo fmt` reflowed `OsAction`'s struct variants to one line each and the documented
> `#[prop]` attributes to their own line).
>
> - **Rustdoc clean**, both builds: `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
>   --document-private-items --features ssr` (and `--lib --features hydrate --target
>   wasm32-unknown-unknown`). It had 14 warnings: 11 public docs linking to private items, now
>   allowed in `Cargo.toml` `[lints.rustdoc] private_intra_doc_links` (an application, its docs
>   include private items), and 3 stale links fixed. New `doc` job in CI runs both; AGENTS.md §2
>   lists the command and the step.
> - **Module headers**: the ten files without `//!` have one.
> - **`server/`** (slice 1): about 330 items, naming the `OsAction` and the method and path it
>   sends, microversions and extensions.
> - **`components/`** (slice 2): about 160 docs, private components included (`DialogView`,
>   `DataTable`, the nav menus…); the dialog engine's fields and variants (`Source`, `Kind`,
>   `Field.required`/`default`, hooks, `Phase`); each op names the `OsAction` it builds.
> - **`pages/`** (slice 3): every column set, search and key helper, page and tab component,
>   including the pages that `admin_list!`, `list_page!` and `paged_page!` generate.
> - **`model/` and the crate root** (slice 4): the 93 undocumented `OsAction` variants now name
>   their Horizon dialog and the method and path they send; about 35 fields where a reader would
>   ask (units, `None` as *any*, names vs IDs: `LaunchSpec`, `RuleSpec`, `QosRuleSpec`,
>   `LbMonitorSpec`, `Image.size` in bytes…); `i18n.rs`, `prefs.rs`, `app.rs`, `lib.rs`.
> - **Drift fixed**: the `Exec` *Off* mode, `console.rs` claiming the only read-only POSTs,
>   comments stacked on the wrong item (`flavor_access`, `keymgr::secret_body`, `NODE_R`/`STACK_R`,
>   a stray line on `ops::Op`, an L7 section header used as `L7PolicyCreate`'s doc), `Vals`
>   claiming the choice lists, `ratio` for a limit of 0, `Fault`'s nonexistent date,
>   `PoolSetMembers`' path without `/v2`, `lib.rs` calling the crate read-only.
> - **Measured after** (`cargo clippy --features ssr --lib -- -W missing_docs
>   -W clippy::missing_docs_in_private_items`): 1,850 items lack a doc (2,642 before), all of
>   them struct fields and enum variants (self-explanatory row fields, server fn arguments);
>   functions and types: 0.
> - **No roadmap numbers in the code** (user's call): the ~730 `roadmap N` / `item N` / `slice N`
>   references in `src/` comments and rustdoc, the 23 in test assertion messages and the
>   `[log] keep` warning, and those in `Cargo.toml`, `deny.toml`, `rustfmt.toml`, `ci.yml` and
>   `style/main.css`, are gone; where the number carried the reason, the sentence now says it.
>   AGENTS.md (comments section) says not to cite them.
> - **Lint question settled**: no `missing_docs` lint, since it would demand those 1,850 fields;
>   AGENTS.md (comments section) says so and asks review to keep functions and types documented.
> - Verified: `cargo fmt`, both clippy variants and both `cargo doc` variants clean; 609 tests
>   pass. Not in the browser: nothing visible changed.

**Goal.** A contributor (or a fresh session) can read any module or function and learn what it
is for, its contract and its gotchas from its doc comment, without reverse-engineering the code.
Most of the code already has good `///` comments (they explain *why*: Neutron quirks, Horizon
behaviour, roadmap numbers), but coverage is uneven, and nothing keeps it from slipping.
Improve what is there, fill the gaps that matter, and add a lint so new code keeps up.

Measured on 2026-11-06 with `cargo clippy --features ssr --lib -- -W missing_docs
-W clippy::missing_docs_in_private_items` (the `ssr` build only; `hydrate`-only code is not
counted): 2,338 items lack a doc comment. 1,745 are struct fields and enum variants, mostly the
self-explanatory row fields in `model.rs` (1,506 of the total), which are not worth a comment
each. The rest is what matters: 269 functions, 13 methods, 22 constants, 9 modules, 8 structs,
6 enums and 8 type aliases. Functions and types by file: `server/mapping.rs` 33,
`components/ops.rs` 33, `pages/admin.rs` 32, `server/fetch.rs` 23, `model.rs` 18,
`pages/details.rs` 14, `pages/identity.rs` 13, `server/actions.rs` 11, then 10 or fewer each.
Files with no `//!` module comment: `main.rs`, `app.rs`, `components/mod.rs`,
`components/widgets.rs`, `pages/mod.rs`, `pages/login.rs`, `pages/instances.rs`,
`pages/instance_detail.rs`, `pages/overview.rs`, `server/config.rs`.

**Implementation.**

1. Module comments (`//!`) for the ten files above: what the module holds and how it fits
   (AGENTS.md describes the layers; link to it rather than repeat it).
2. Doc comments for every function, method, type, constant and enum, worst files first.
   Follow the house style: one summary line, then the contract and the *why* (OpenStack
   behaviour, Horizon parity, safety rule), with the roadmap item when it explains the
   design. Don't restate the signature. Name the `OsAction` and the endpoint a server fn
   reaches. Mark panics and the `ssr` / `hydrate` split where it matters.
3. Struct fields and enum variants: only where the name doesn't say it all (units, `None`
   meaning, Neutron's `null` as *any*, IDs vs names). Leave plain row fields alone.
4. Review the existing comments for drift while there: comments that cite a removed field or
   behaviour (e.g. after item 93 dropped `shared` from the firewall actions) or a renamed
   function.
5. Make rustdoc clean: `cargo doc --no-deps --features ssr` with
   `RUSTDOCFLAGS="-D warnings"` (broken intra-doc links such as `` [`Field::new_line`] ``,
   bare URLs, invalid code blocks). It could not run in this session (permission denied
   writing the doc fingerprint under `target/`), so its warning count is still unknown;
   check it first. Also run it for `hydrate`.
6. Keep it from slipping: in `Cargo.toml` `[lints]`, `rust.missing_docs = "warn"` and
   `clippy.missing_docs_in_private_items` for functions only if clippy can scope it
   (it can't per item kind, so probably keep it off and rely on review), and add the rustdoc
   check to AGENTS.md's verify commands (and CI if there is one).
7. Split into slices by layer to keep reviews small: `server/` first (it carries the safety
   rules), then `components/`, then `pages/`, then `model.rs` and the rest.

**Open questions.** Whether to enforce with a lint (`missing_docs` only covers the public API,
and almost everything here is `pub` inside one crate, so it would also demand the 1,745 fields
and variants) or by review only. Whether doc comments may stay in English while the UI is
bilingual (they should: code is English throughout).

## 98. Subtle CSS motion on tabs, nav bars, menus and dialogs

> ✅ **Done** (2026-11-10), CSS only (`style/main.css`). Tokens on `:root`: `--motion-fast` 120ms,
> `--motion` 160ms, `--ease` `cubic-bezier(.2, 0, 0, 1)`, all `0ms` in one global
> `prefers-reduced-motion: reduce` block. A *Motion* section at the end of the file: colour
> transitions on tabs and the secondary bar (`color`, `border-bottom-color`: the underline
> fades in place), the primary bar, the dashboards and the utility menus (`background-color`,
> `color`) and `.btn` (`background-color`, `border-color`, `color`); one-shot `motion-drop`
> (opacity and 4px `translateY`) on `details[open] .menu-list` (utility and row menus) and
> `.combo-pop`; `motion-fade` on `.modal-backdrop` and `motion-rise` (opacity, `scale(.98)`) on
> `.modal`, on open only. The busy bar animates `transform: translateX(-100% → 250%)` instead
> of `left` (the same path; no layout per frame). Checked in Brave: the computed transitions
> and the animations on a row menu and *Create Volume* (160ms each), every duration `0s` and
> no animation under emulated reduced motion, the busy bar's keyframes `transform` only.
> Left out on purpose: the tab pane fade (step 4) and the wizard step fade. Without a wrapper
> per pane, `.tabs + *` would replay on every refetch of a polled detail page (item 46), and
> giving every `Tabs` user a `tab-pane` wrapper wasn't worth it for this. No DevTools
> *Performance* trace was recorded; the keyframes animate only `opacity` and `transform`, and
> the transitions only colours.

**Goal.** Switching a tab, a panel group (primary bar) or a panel (secondary bar), opening a
menu or a dialog changes state instantly today: the active underline or background just jumps.
A short, quiet transition makes the change easier to follow without slowing anyone down.
Moonlight is a tool for operators, so the motion must stay barely noticeable: 100 to 160 ms,
no bounce, no slide-ins across the page, nothing that delays a click or a keyboard user.
Horizon has none of this (Bootstrap's own fades aside); this is polish, not parity.

Hard limit: the animations must never load the browser. Only `opacity`, `transform` and colours
are animated (compositor or paint only, never `width`, `height`, `left`, `top`, `padding` or
`margin`, which re-run layout); no new infinite animations; no `transition: all`; no permanent
`will-change`; nothing on table rows (lists reach hundreds of rows, item 88); and everything
off under `prefers-reduced-motion: reduce`.

**Implementation.** CSS only, in `style/main.css`; Rust only where an element needs a class.

1. Motion tokens on `:root` next to the colour tokens: `--motion-fast: 120ms`,
   `--motion: 160ms`, `--ease: cubic-bezier(.2, 0, 0, 1)`; one global
   `@media (prefers-reduced-motion: reduce)` block that sets them to `0ms`, so new rules
   inherit the opt-out (the per-rule `reduced-motion` blocks that exist today can stay).
2. Tabs (`.tabs button`, `.tabs a`, `Tabs` in `pages/details.rs`) and the secondary bar
   (`.secondary-bar .panel`): transition `color` and `border-bottom-color`. The underline
   fades in place rather than sliding from the old tab: a sliding indicator needs a measured
   position (JS, layout reads) and that is the kind of cost to avoid.
3. Primary bar (`.primary-bar .group`, `PrimaryNav` in `components/layout.rs`) and the
   utility bar's `.dashboards > *` and `.menu > summary`: transition `background-color` and
   `color` on hover and active.
4. Tab content: when the active tab changes, fade the new pane in (`opacity` 0 → 1 with a
   2–4px `translateY`, `--motion`) with a one-shot `@keyframes` on the pane's wrapper. Find
   where each `Tabs` user renders its pane (details pages, instance tabs, volume tabs) and give
   the wrapper a `tab-pane` class; the animation replays because Leptos inserts a new node.
   Check it does not replay on every refetch of a polled detail (item 46): only when the pane
   node is replaced.
5. Menus (`.menu-list` under `details.menu[open]` and `.row-menu`, and the custom dropdown in
   `components/select.rs`): one-shot fade plus 4px `translateY` on open. No close animation
   (the native `<details>` removes the list at once; faking it needs JS).
6. Dialogs (`.modal-backdrop`, `.modal` in `components/dialog.rs`): backdrop fades in, the
   dialog fades and scales from `.98`, on open only. The wizard's step change (`.wizard-pane`)
   can reuse the `tab-pane` fade.
7. Buttons (`.btn`): `background-color`, `border-color` and `color` on hover, `--motion-fast`.
8. While there, the busy bar (`.busy-bar`, item 11) animates `left`, which triggers layout on
   every frame for every busy row: switch it to `transform: translateX(…)` with the same look.
9. Check: Chrome DevTools *Performance* trace of switching tabs and opening a menu and a dialog
   shows no *Layout* or *Recalculate Style* caused by the animations beyond the class change,
   and *Rendering › Paint flashing* only flashes the changed control. Test light and dark
   (item 18), with `prefers-reduced-motion` emulated, and on a list with many rows.

**Open questions.** Whether the tab pane fade (4) and the dialog scale (6) are wanted at all,
or only the colour transitions on the controls themselves; decide by looking at them in the
browser.

## 99. 🐞 FIX: the VNC console doesn't fit its frame; the last lines are cut off

> ✅ **Done** (2026-11-10). ttcp-dev serves noVNC's `vnc_lite.html`, the token inside its `path`
> parameter. The *Console* tab's frame loads `RemoteConsole::frame_url()` (`model.rs`): Nova's
> URL with `scale=true&resize=scale` added for a noVNC console (`kind` `novnc` or `protocol`
> `vnc`), every existing parameter kept, one already set not repeated, a fragment kept last,
> SPICE untouched (test `the_frame_asks_novnc_to_scale_and_keeps_the_token` in
> `server/console.rs`). *Open the console alone* keeps Nova's URL as it is. `.console-frame` is
> `max(360px, calc(100dvh - 370px))` tall with `resize: vertical`: on a 1502 × 758 window the
> page is exactly the window's height (it was 27px taller with a 340px offset, and the whole
> frame ran past the bottom before), and the guest's 1024 × 768 screen shows whole, scaled
> into the 388px frame. At 390px wide (emulated phone) it fits the frame's width with no
> horizontal scroll; the page still scrolls there because of the tall header (item 101).
> Keyboard input not typed into (an instance at its login prompt, in a shared project); the
> change doesn't touch it. A *Fit / 1:1* toggle in `.console-bar` (`.console-zoom`, noVNC only,
> since SPICE can't scale): *1:1* loads Nova's URL as it is (native size, sharp text, scrolling
> inside the frame), *Fit* the scaled one; the choice is kept in this browser's
> `localStorage` (`moonlight.console.fit`, best effort; *Fit* by default). A new `src` reloads
> noVNC, which reconnects with the same token: checked both ways on ttcp-dev ("Connected to
> QEMU" each time).

**Goal.** The instance *Console* tab (item 31) shows noVNC in an iframe, but the remote screen
is not scaled to the frame: the bottom rows of the console (the prompt you are typing at) fall
below the frame's edge. Today the only ways to work with it are scrolling inside the frame
(which hides the top while you read the bottom) or *open alone*, a full browser tab.
The console in the tab should be usable as it is: the whole remote screen visible inside the
frame, scaled down when the frame is smaller than the guest's resolution, at any window size,
and following the window when it is resized, with no scrollbar inside the frame. *Open alone*
stays for those who want it bigger.

**Implementation.** Where it is now: `ConsoleTab` in `pages/instance_detail.rs` renders
`<iframe class="console-frame" src=c.url>` (`c: RemoteConsole`, `model.rs`, from
`server/console.rs`); `.console-frame` in `style/main.css` is `width: 100%;
height: min(75vh, 820px)`. The frame is another origin (Nova's noVNC proxy), so Moonlight
cannot reach inside it; the fix goes through noVNC's own URL options and the frame's size.

1. Ask noVNC to scale. noVNC reads options from the query string: `vnc_lite.html` (and the
   old `vnc_auto.html`) take `scale=true` (`rfb.scaleViewport`); `vnc.html` takes
   `resize=scale` (and `resize=remote` would ask the guest to change its resolution: don't,
   it changes the instance). Add a pure `fn console_frame_url(url: &str) -> String` next to
   `remote_console` in `server/console.rs` (or in the page) that keeps every existing query
   parameter (the `token` above all) and appends `scale=true&resize=scale` for a noVNC URL
   (`protocol` `vnc`, `type` `novnc`); unknown options are ignored by both pages. Leave SPICE
   (`spice_auto.html` has no such option) unchanged. Use it for the iframe only; *open alone*
   keeps Nova's URL as it is (or also scaled: decide when testing). Tests: token kept, a URL
   with and without `?`, an existing `scale`/`resize` not duplicated, SPICE untouched.
2. Size the frame to the space left, not a fixed cap: `height: calc(100dvh - <header, tabs and
   console bar>)` with a sensible `min-height` (≈ 360px), so scaling has room and the page
   itself does not scroll to reach the console. Optionally `resize: vertical` so the user can
   enlarge it. noVNC rescales on its own window's resize, so the frame following the window is
   enough.
3. Check first on the test cloud which page `novncproxy_base_url` serves (`vnc_lite.html`,
   `vnc_auto.html` or `vnc.html`) and the noVNC version, then verify in the browser: the full
   screen visible in the tab at a laptop-size window and a narrow one, text still readable,
   keyboard input works after a click, *open alone* unchanged. Opening the tab creates a
   console token, so it only works with `[console] enabled = true` and `[writes] mode = on`
   (item 31): do this on the test cloud only.

**Open questions.** Whether an old noVNC on the cloud honours `scale` (if not, the fallback is
only the larger frame from step 2). Whether to offer a *Fit / 1:1* toggle in `.console-bar` for
small fonts that become hard to read when scaled down.

## 100. Network Topology: a note instead of the drawing when the project sees too many networks

> ✅ **Done (2026-11-11).** Open questions settled with the user: the *List* view stays available
> over the limit, and every network the drawing would show counts (own, shared, external). So the
> server still fetches everything (step 3 dropped): `fetch::topology` only stamps
> `Topology.max_networks` from `[network] topology_max_networks` (default 50, `0` = no limit;
> `prefs.rs`, `moonlight.conf.example`, `CONFIGURATION.md`). The limit travels with the data, not
> through `dialog::prefs()`, because client prefs arrive after hydration and the page would draw
> first. `Topology::too_many()` (model, tested: at the limit it still draws, 0 never) drives
> `TopoBody` (`pages/topology.rs`): both tabs show `TooMany`, the message from
> `i18n::topology_too_many` (EN + ES) plus *Show as list* and *Networks*, and the size, labels,
> collapse and centre buttons are disabled. Checked in the browser with the limit at 5 (6
> networks): the note on both tabs, the list with 16 rows, no console errors. Then restored to 50,
> where it draws as before (9 calls, 0.8 s).

**Goal.** *Project › Network › Network Topology* (item 20) draws every network the project can
see (its own, shared and external ones, as on the Networks panel) with their routers and
instances. With many networks the *Topology* columns and the *Graph* become unreadable, slow to
lay out and heavy for the browser (one SVG node per network, device and link). Above a limit
set by the operator, both tabs show a note instead of the drawing: the project sees *N*
networks, more than the topology draws (the limit), with a link to the *Networks* panel.
Under the limit nothing changes. Horizon has no such limit (it just draws everything).

**Implementation.**

1. Setting: `[network] topology_max_networks = 50` (`0` = no limit) in `NetworkPrefs`
   (`src/prefs.rs`, default in its `Default`, a defaults test), documented in
   `moonlight.conf.example` and `moonlight.conf` next to `fip_topology_check`, and in
   `server/settings.rs` if it lists the keys. It reaches the page through `dialog::prefs()`
   like the other `[network]` options.
2. What counts: the networks the drawing would show, `Topology.networks` as
   `mapping::topology` builds it from `fetch::topology` (`server/fetch.rs`, own + shared +
   external from `net_lookups`). The session is scoped to one region, so this is already the
   count per region.
3. Server side, so a big project costs neither the client nor the cloud: in
   `fetch::topology`, run `net_lookups` first; when the count is over the limit, skip the
   router, port, server and floating IP GETs and return a `Topology` with no devices or links
   and a new `too_many: Option<usize>` (the count; `None` when drawn). The price is one
   sequential round trip before the others for every project; if that shows in the timing
   chip, keep the five GETs in parallel and only drop devices and links from the reply.
   Decide by measuring.
4. Page: in `TopoBody` (`pages/topology.rs`), when `too_many` is set, render a
   `<p class="muted topo-empty">` note (new `K::TopologyTooMany` with the count and the limit,
   EN + ES) and a link to `/project/networks` instead of `ColumnsView` / `GraphView`. Disable
   the drawing toolbar buttons (size, labels, collapse, centre) while the note is shown.
5. Tests: a pure `fn over_limit(count, max) -> bool` (0 = never; at the limit is still drawn)
   and the mapping/fetch path that leaves devices and links empty; i18n keys in both languages.
   In the browser: set the limit below the test project's network count in `moonlight.conf`
   and check both tabs show the note, then restore it.

**Open questions.** Whether the *List* view (`TopoList`, a table, cheap to render) should stay
available over the limit (then step 3 must keep fetching devices and links, and only the two
drawings are replaced). Whether shared and external networks count towards the limit or only
the project's own (the request says every network the project sees; external ones are usually
few, shared ones may be many).

## 101. Phone view: fold the header's bars and menus into one or two buttons

> ✅ **Done (2026-11-11).** `MobileBar` (`components/layout.rs`) is rendered before the utility
> bar and shown instead of the three bars by the 720px media query (`style/main.css`, *Phone
> header*). It is the panel groups' blue (`--primary`), at the user's request. It holds ☰
> (`NavSheet`: the dashboards as tabs, *Admin* only for admins from `info`, then the current
> dashboard's groups and panels from `nav::dashboard` / `Group::visible`, the current one
> `aria-current`), the logo, the project name over `place(path)` (*Network › Routers*, a detail
> page keeps its panel; tested) and the write badge's eye (`WriteBadge`, shared; the text hides at
> phone width). *Account* holds user and domain, *Region* (only when there are several),
> *Project* with its search, then theme, language, links and *Sign Out*. The menu bodies were
> extracted, not copied (`RegionChoices`, `ProjectChoices`, `UserItems`; `ThemeSegments` takes
> its heading id so the two copies don't share one). Sheets are `<details class="menu">`,
> full-width under the bar (`position: fixed`), and close on navigation (an effect on the path),
> on outside clicks and on Escape, which gives focus back to the button. The desktop menus never
> had Escape, so that was added for the sheets only. Measured at 390×844: the header goes from
> 226 px to 48 px, with no horizontal scroll and no duplicate ids. Also checked at 360×740,
> light and dark, a panel pick, Escape, and at 721 px the desktop header is unchanged (132 px).
> Not checked: a screen reader, the jobs tray at phone width, an admin user's *Admin* tab and
> a multi-region *Region* list (the test user has neither).

**Goal.** On a phone the header takes most of the screen. Below 720px the utility bar wraps
(brand, region, project and user menus on one row, *Project / Admin / Identity* on another),
then come the primary bar (panel groups: *Compute*, *Volumes*, *Network*…) and the secondary
bar (the group's panels), and `.header` is `position: sticky`, so all of it stays on screen
while scrolling. At phone width it should fold into one slim bar: the brand, the current place
(e.g. *Compute › Instances*), and one or two buttons that open the rest:

- **☰ Navigation**: the dashboards (*Project*, *Admin* for admins, *Identity*), and under the
  current one its groups and panels as a two-level list, the current panel marked. Picking a
  panel navigates and closes it.
- **Account / context** (the project name or the user icon): *Region*, *Project* (with its
  search), and what the user menu holds today (*Language*, *Theme*, *Help*, *Change Password*,
  *Sign Out*).

Wider screens are unchanged. Horizon's Bootstrap header collapses behind a toggle on narrow
screens too (check how its side menu behaves before copying it). The read-only / dry-run badge,
hidden today below 720px (`.badge-ro { display: none; }`), must stay visible in the slim bar
(the eye icon alone): it is a safety signal, not decoration.

**Implementation.** Where the header is: `Layout`, `PrimaryNav`, `RegionMenu`, `ProjectMenu`,
`UserMenu` in `src/components/layout.rs`; navigation data in `src/components/nav.rs`
(`dashboard(path)`, `active(path)`, `Group::visible(&caps)`); CSS in `style/main.css`
(`.utility-bar`, `.dashboards`, `.primary-bar`, `.secondary-bar`, the
`@media (max-width: 720px)` block).

1. Decide the layout by CSS, not by JS. The server does not know the screen width, so a
   width signal would render one header on the server and another after hydration (a
   hydration mismatch, AGENTS.md). Render both: the current bars and a new
   `<div class="mobile-bar">`; the media query shows one and hides the other (`display: none`
   keeps the hidden copy out of the accessibility tree and tab order).
2. Menus as native `<details class="menu">`, like the others, so they work before hydration
   and get the existing outside-click and Escape handling (`install_menu_dismissal` in
   `components/dialog.rs`). The ☰ panel is a full-width sheet under the bar
   (`position: fixed`, `max-height` of the viewport, scrolling inside), not a dropdown.
3. Reuse, don't copy: build the ☰ list from the same `nav::dashboard` / `visible(&caps)` data
   `PrimaryNav` uses (from `info`, in a `<Transition>`, so SSR and client agree, as item 85
   learned), and extract the menus' bodies (`RegionMenu`'s list, `ProjectMenu`'s search and
   list, `UserMenu`'s items, `ThemeChoices`, `LanguageChoices`) into components used by both
   headers. Close the sheet on navigation (watch `location.pathname`).
4. The slim bar's text: the project name (from `info`, as `ProjectMenu` shows it) and the
   current place, `nav::active(path)`'s group and panel labels (detail pages fall back to the
   group). Two short lines, or one line `project · Compute › Instances`, each part with its
   own ellipsis so a long project name can't push out the panel.
5. Sticky: only the slim bar stays sticky at phone width (≈44px; measure today's full
   header height first, to report the gain).
6. i18n: `K::Navigation`, `K::Account` (or reuse existing keys) for the buttons'
   `aria-label`s, EN + ES.
7. Verify in the browser at 390×844 and 360×740 (Chrome DevTools device emulation) and at
   721px and up (unchanged): every dashboard, group and panel reachable, the project switch
   and sign-out work, the dry-run eye shows, no horizontal scroll, keyboard and screen reader
   reach both buttons, light and dark. Also check a page that already has its own tab bar
   (item 96) and the jobs tray (item 87) at phone width.

**Decided with the user (2026-11-10).** Two buttons for now (☰ *Navigation* and *Account*),
the fold at the existing 720px breakpoint, and the slim bar shows the project name as well as
the current place.

## 102. WebSSO login CSRF: the start route becomes a same-origin POST; optional strict origin

> ✅ **Done.** `websso::start` is now `POST /auth/websso/start` (`main.rs`, form field `choice`),
> covered by `same_origin_only`; its logic is the pure `websso::start_target` (`404` WebSSO off,
> `400` unknown or missing choice). The login page keeps its layout: the federated *Sign In* is a
> `<button form="websso-start">` that submits a hidden plain `<form method="post">` rendered
> after the `ActionForm`, whose hidden `choice` input follows the select. `[websso]
> strict_origin` (default `false`; `settings.rs`, `WebSso::strict_origin`) makes
> `origin_allowed` refuse `null` and a missing `Origin`; every successful WebSSO login now logs
> `origin=…` at `info`. Docs: `websso.rs` header (what the nonce guards, the residual race),
> `CONFIGURATION.md`, `moonlight.conf.example`, `ARCHITECTURE.md` (sequence diagram, design
> points, *Web security* table), `SECURITY.md` (new *Start is a same-origin POST* row, limitation
> 1 reworded to the race). Tests: `the_start_route_redirects_a_configured_choice_only`,
> `origin_allowed` strict on and off, `is_callback` does not exempt `START`, a cross-site
> `iframe` row in `writes_must_come_from_the_same_origin`, the setting's default and parsing;
> 675 tests pass, both clippy variants clean. Measured on the dev server (dry-run, test cloud):
> `GET` start answers `405`; `POST` with `Sec-Fetch-Site: cross-site` answers `403`; same-origin
> `POST` answers `303` to Keystone with the nonce cookie; in Brave, the choice select switches the
> button between the two forms, the federated button reached the identity provider's sign-in
> page, and a hand-made form and a `fetch` from `http://localhost:3000` (another site) both got
> `403`. Not verified: a full federated round trip and a password sign-in, which need the user's
> credentials.

**Goal.** Found by the 2026-11-11 security review. The WebSSO callback (`POST /auth/websso`,
item 80) is the one cross-site POST `same_origin_only` lets through, guarded by the
`__Host-ml_sso` nonce cookie and `websso::origin_allowed`. Neither guard stops a *login CSRF*
today, where a victim ends up signed in as the attacker and whatever they then create (a key
pair, a secret, an application credential) lands in the attacker's project:

- `origin_allowed` accepts `Origin: null` and a missing `Origin`, because Keystone's
  auto-submit page was seen posting `null` on the test cloud (`Referrer-Policy: no-referrer`).
  Any attacker page can send `Origin: null` too (a form POST under a `no-referrer` policy), so
  the origin check adds nothing against a hostile page.
- The nonce is set by an unauthenticated `GET /auth/websso/start?choice=…`. A hostile page
  can load that URL in a hidden iframe in the victim's browser: `X-Frame-Options: DENY` stops
  the frame from rendering, but the `Set-Cookie` (`SameSite=None; Secure`) still lands. The
  attacker then posts their own unscoped token to the callback with a fresh nonce, and wins.

Fix the planting step, which works in every browser: the nonce must only exist when the user
submitted Moonlight's own login page. Then offer, as a second layer, a strict origin check
operators can turn on when their Keystone sends its real `Origin`. The residual risk after
both is a race against a victim who is at the identity provider at that moment; the design
allows nothing smaller, since Keystone's POST carries only `token`.

**Implementation.**

1. **Start route as a same-origin POST.** In `main.rs` register `websso::START` with
   `axum::routing::post`; `websso::start` takes `axum::Form<BTreeMap<String, String>>` and reads
   `choice` from it (same `303` to `WebSso::start_url`, same `400`/`404`). `same_origin_only`
   then covers it with no new code: an iframe, image or `window.open` from another site sends
   `Sec-Fetch-Site: cross-site` (or a foreign `Origin` on old browsers) and gets `403`.
   `websso::is_callback` keeps exempting only `POST /auth/websso`; a test must assert the start
   path is *not* exempt.
2. **Login page.** `pages/login.rs` renders the federated button as an `<a rel="external">`
   inside the password `ActionForm`. Forms cannot nest and `ActionForm` intercepts submits, so
   render two sibling forms: the `ActionForm` when the *Authenticate using* choice is
   `credentials`, else a plain `<form method="post" action=WEBSSO_START>` with
   `<input type="hidden" name="choice">` bound to the choice signal and the *Sign In* button.
   `leptos_router` does not intercept plain form submissions (checked: no `submit` handling in
   0.8), so no `rel="external"` equivalent is needed; verify once in the browser.
3. **`[websso] strict_origin`** (default `false`): `settings.rs::WebSso`, `websso::WebSso`,
   `moonlight.conf.example`, `CONFIGURATION.md`. When `true`, `origin_allowed` refuses `null`
   and a missing header and accepts only `WebSso::keystone_origin()`. Log the `Origin` value
   of every successful callback at `info` (it is Keystone's, never secret) so an operator can
   see whether their Keystone sends its origin before turning the setting on. Keep the
   default off: the test cloud sends `null`.
4. **Docs.** `websso.rs` module header (it currently says the nonce guards against login
   CSRF: say what it guards and what remains), the *Web security* table in `ARCHITECTURE.md`,
   `CONFIGURATION.md`'s `[websso]` section. State the residual race plainly.

**Tests.** `websso.rs`: the start handler's choice-to-redirect logic as a pure function (both
URL shapes, unknown choice refused) so the handler is thin; `is_callback` exempts only the
callback; `origin_allowed` with `strict_origin` on and off (`null`, absent, Keystone's,
another port, another host). `server/mod.rs`: the existing `same_origin` table already covers
the cross-site `POST` refusal; add a row for `POST /auth/websso/start` with
`Sec-Fetch-Site: cross-site` and `Sec-Fetch-Dest: iframe`. Settings: the new key's default
and parsing. Browser (test cloud, which federates): the password form still signs in, the
federated button reaches the identity provider and back, and a hand-made cross-site form
posting to the start route gets `403`.

**Open questions.** None. Decided with the user (2026-11-11): both layers, strict origin off
by default.

## 103. Tables keep filter, sort and drawers across refetches; keyed rows; debounced search

> 🚧 **In progress.** 2026-11-11: steps 1, 3, 4 and 5 done, step 2 for filtering and sorting.
> **State** (`components/table.rs`): instead of a prop on 78 call sites, `Layout` provides
> `TableStates`, a map from `table_key(path, search fn address, column headers)` to a
> `TableState` of `ArcRwSignal`s (typed text, filter, sort, open drawers). `DataTable` takes its
> state from there (fresh when there is no context), so a table rebuilt by a refetch or a polling
> round finds the same signals; reference-counted, so they outlive the rebuilt table, and the map
> keeps only the current path's entries (leaving a page forgets its filter, as in Horizon).
> Drawers are keyed by `row_keys` (the `Select` ID, else the search text, `#2`… on repeats)
> instead of row positions; `toggle_open` / `retain_visible` are generic over the key.
> **Keyed rows**: the body is a `<For>` over the visible rows keyed by `(lang, row key)`, inside
> a block that re-renders only when the table turns empty or not, so a keystroke or a sort moves
> rows instead of rebuilding them. **Debounce**: the box writes `typed`; a 150 ms
> `set_timeout_with_handle` (per table, through the shared `ArcRwSignal`, so a keystroke still
> lands if a refetch rebuilds the table meanwhile) copies it into `filter`. **Lazy menus**:
> `RowActions` keeps its `Vec<MenuItem>` signature (60 callers unchanged) but renders the
> menu's `<li>`s on first open, then places it in the next animation frame. Tests:
> `drawers_stay_open_across_sorts_and_close_when_filtered_out` (keyed),
> `row_keys_use_the_id_and_stay_unique`, `a_table_key_names_the_path_the_search_and_the_columns`,
> `table_states_forget_other_pages`. Verified in the browser (dry-run, the test cloud, Images,
> 33 rows): 33 right after typing `ubu` and 6 once the pause passed; descending sort, the filter
> and an open drawer all survive *Refresh*; a row that stays visible keeps its DOM node while
> the filter narrows; menus have no items until opened (then 1 item, placed); leaving for
> Networks and coming back clears the filter; no console warnings. Instances had no servers, so
> the polling round itself was not exercised (it rebuilds through the same path as *Refresh*).
> `paged_table` (item 88) gets the same sort and drawer persistence for free; its filter was
> already page-level. **Left:** a refetch still rebuilds the table's rows (state kept, DOM
> redrawn), because pages mount `DataTable` inside `render(data.get(), …)`. Diffing on refetch
> needs a long-lived table fed with `rows: Signal<Vec<T>>`, i.e. changing every page's
> `render` closure; start with `list_page!` (`pages/lists.rs`) and `pages/instances.rs`, the
> pages that poll, and measure Instances with the performance panel before and after.

**Goal.** Found by the 2026-11-11 design and performance assessment. Every list page mounts its
`DataTable` inside the `render(data.get(), …)` closure (`pages/lists.rs`, `pages/instances.rs`,
`components/pager.rs::paged_table`), and the filter, sort and open-drawer signals are created
inside `DataTable` itself (`components/table.rs`). So each refetch, which is every `data_version`
bump after a dialog and every round of `poll_while_busy` (item 46, 5 s), builds a brand-new
table: the filter text is wiped, the sort returns to default, drawers close, the whole row DOM
is thrown away and redrawn. Rows are unkeyed (`collect_view` over `visible`), so each keystroke
in the filter rebuilds every visible row, each with its `RowActions` menu built even while
closed: a project with a thousand instances rebuilds thousands of buttons per character.
Horizon keeps the filter and sort while its tables auto-refresh. Expected: typed filter, chosen
sort and open drawers survive a refetch and a polling round; typing in the filter is smooth on
large lists; a refetch only touches the rows that changed.

**Implementation.**

1. **Hoist the state.** A `TableState { filter, sort, open }` of `RwSignal`s, created once by the
   page outside the `render` closure (next to `select`) and passed to `DataTable` as an optional
   prop; `DataTable` creates its own when none is given, so the detail-page tables
   (`pages/details.rs`) are untouched. `open` is a `Vec<usize>` of row positions today: key it
   by the row's key (`Select::key`, or a new `key: fn(&T) -> String` prop for tables without a
   checkbox column) so a drawer stays open when a refetch reorders rows; `retain_visible` /
   `toggle_open` become keyed, their unit tests follow.
2. **Keyed rows.** Render the body with `<For each=… key=…>` over the visible rows so Leptos
   diffs by key instead of replacing the `<tbody>`; cells are closures of the row, so a changed
   row re-renders only itself. The cleanest shape is one long-lived table per page fed with
   `rows: Signal<Vec<T>>` from the resource; if that fights `render`'s `Result` handling, keep
   the rebuild on *error → ok* transitions only. Measure before/after with the browser
   performance panel on Instances with polling on.
3. **Debounce the filter** (~150 ms): the input writes a local signal, a
   `set_timeout_with_handle` copies it into `filter`; `visible`, the empty state and the
   `displaying` count keep reading `filter`.
4. **Lazy menus.** `RowActions` (`components/dialog.rs`) takes a `Vec<MenuItem>` built per row
   at render time; take a `Fn() -> Vec<MenuItem>` (or a `StoredValue`) and build the items when
   the menu opens. Every page's actions column changes signature; `rg "RowActions"`.
5. **Hydration.** The hoisted signals start empty, so the first client render stays identical to
   the SSR output; check the console for hydration warnings on Instances and Images.
6. **Verify** (dry-run, dev server): on Instances with a server in a transitional state, type a
   filter, open a drawer and change the sort, then wait a polling round: all three survive; on
   Images or Flavors with hundreds of rows, typing is not laggy. Then `cargo nextest` for the
   keyed helpers.

Open: whether `paged_table` (item 88) needs the same hoisting. Its filter is already a page-level
query signal, so only the client-side sort and drawers apply there.

## 104. Full lists send a page size of 1000; lookup-cache misses coalesce

> ✅ **Done.** 2026-11-11. `server/fetch.rs`: `list_all!` / `list_where!` now go through
> `list_paged!`, which sets `builder.limit(LIST_PAGE.into())` (`LIST_PAGE: u16 = 1000`, so it
> fits the `i32` and `u32` setters) before the caller's filters. Every builder the macros use has
> `.limit()`, so the planned `list_unpaged!` was not needed; the two hand-written `paged` calls
> (Keystone projects in `project_names`, Cinder messages in `volume_detail`) became `list_all!`.
> **Total cap**: `[ui] max_list_items` (default 10 000, `0` = none; `Config::max_list_items`,
> `settings::DEFAULT_MAX_LIST_ITEMS`) fetches with `Pagination::Limit(cap + 1)`, and `within_cap`
> turns more than `cap` rows into the new `ErrorKind::TooLarge` (*List too large*, en/es,
> `widgets::error_text`; not retryable). **Calls**: left as one call per paged list (the honest
> option). **Coalescing**: `cached()` is moka `try_get_with`; an error reaches every waiter
> (`Arc::try_unwrap` or clone) and is not stored. Tests: `concurrent_misses_on_one_key_share_one_fetch`
> (two `tokio::join!` callers, one fetch, same `Arc`; errors shared, not kept),
> `a_list_over_the_cap_fails_instead_of_being_cut`,
> `max_list_items_defaults_to_ten_thousand_and_zero_turns_it_off`. Docs: CONFIGURATION.md and
> `moonlight.conf.example` (`max_list_items`), ARCHITECTURE.md *Reads*, AGENTS.md gotcha
> "`Pagination::All` sends no `limit`". Verified on the test cloud (dry-run) with a scratch
> `LIST_PAGE = 2` and then 1000: Images 33 rows both times (2.13 s → 0.21 s), Networks 7 and
> Security Groups 1, no console errors, so `next` links and the SDK's marker fallback are
> followed with a `limit`. Cinder's `volumes_links` goes through the SDK's `<key>_links` branch;
> the project had no volumes to page. The SDK still ends every list with one empty-page GET
> (its `page_limit()` is `usize::MAX`, so a short page doesn't end it), as before.

**Goal.** Also from the 2026-11-11 assessment. Two server-side fixes that touch almost every
page:

- `list_all!` / `list_where!` (`server/fetch.rs`) run `paged(ep, Pagination::All)`, and the SDK's
  `Pagination::page_limit()` returns `usize::MAX` for both variants (`openstack_sdk_core`
  0.22.8, `api/paged/pagination.rs`), so **no `limit` is sent**: each service answers with its
  own default page size and the SDK follows `next` links one by one. Glance's default is 25
  (`limit_param_default`), so two thousand images cost about 80 sequential GETs whenever the
  lookup cache is cold, inside the 20 s request budget, and `counted` reports the whole list as
  one call. Nova and Cinder default to 1000 (`osapi_max_limit`), Keystone and Neutron are
  unpaged unless the operator turns paging on.
- `cached()` in `fetch.rs` is get-then-insert: a page load plus a polling round, or two tabs,
  that miss the same key at the same time all fetch the same list.

Expected: a full list takes as few round trips as the service allows; concurrent misses on one
key share one fetch.

**Implementation.**

1. **Page size.** `const LIST_PAGE: u32 = 1000;` set through the builder: every generated list
   builder Moonlight uses has `.limit(u32)` (`push_opt("limit", …)` in
   `openstack-sdk-<service>-0.22.8/src/…/list*.rs`) except availability zones, services,
   aggregates, limits, roles, role inferences, application credentials, a user's projects and
   flavor access, which are unpaged anyway. A macro can't probe for a method, so flip the
   default: `list_all!` / `list_where!` call `builder.limit(LIST_PAGE)` and the nine unpaged
   modules move to a new `list_unpaged!` (same body, no `limit`). Services clamp a `limit`
   above their cap (Glance `api_limit_max`, Nova/Cinder `osapi_max_limit`), so 1000 is never
   rejected. Paging stops on the service's `next` link or an empty page as today
   (`iter.rs::next_page_from_body`), not on the limit: check Cinder's `volumes_links` (only
   present once a `limit` is sent) is followed, on the test cloud with a `limit` of 2 in a
   scratch run.
2. **Total cap.** `Pagination::Limit(MAX_LIST)` (say 10 000) instead of `All`, so a runaway list
   stops instead of burning the budget. The SDK truncates silently, so when `len == MAX_LIST`
   return an `AppError` telling the user the list is too large for this view (Admin lists are
   paged, item 88; Project panels say so in the error). Open: whether the cap belongs in
   `[cache]`/`[server]` settings; default yes if it is a hard failure.
3. **Call count.** `counted` wraps the whole `paged` future, so a paged list stays one call.
   Either accept it and say so in the chip's tooltip, or add `rows.len().div_ceil(LIST_PAGE)`
   to `calls` after the fetch as an estimate. Decide while implementing; the first is honest.
4. **Coalesce misses.** Replace `cached()`'s body with moka's
   `cache.try_get_with(key, async { fetch.await.map(Arc::new) })`: concurrent callers wait for
   the first fetch, and an `Err` is not stored. It returns `Result<V, Arc<E>>`; `AppError`
   (`model.rs`) is `Clone + Send + Sync`, so unwrap it with
   `Arc::try_unwrap(e).unwrap_or_else(|a| (*a).clone())`. `websso.rs` already uses `get_with`
   for the nonce. Test: a fetch future
   that increments an `AtomicUsize`, two `cached()` calls on one key under `tokio::join!`, the
   counter reads 1 and both get the same `Arc`.
5. **Docs.** ARCHITECTURE.md's `fetch.rs` paragraph (lookups cache, page size), AGENTS.md
   gotcha under *gtema `openstack_sdk`*: `Pagination::All` sends no `limit`, set it on the
   builder. `rumdl fmt .` and `rumdl check .`.

## 105. rustfmt in the workflow, and a CI workflow that runs the AGENTS.md checks

> ✅ **Done.** 2026-11-11. **Supply chain**: `deny.toml` (advisories and yanked versions fail,
> licence allow list, `openssl` / `native-tls` banned, crates.io only, duplicate versions warn)
> and `cargo deny check` in AGENTS.md §2 item 5; SECURITY.md has a *Dependencies and supply
> chain* section. First run: `rustix` 1.1.5 (RUSTSEC-2026-0486) bumped to 1.1.6; `paste`
> (RUSTSEC-2024-0436, unmaintained, via leptos → either_of) ignored with its reason.
> Then `cargo update` (38 semver-compatible bumps: leptos 0.8.23, wasm-bindgen 0.2.130, aws-lc-rs,
> uuid, toml, webpki-root-certs, …). `cargo update -p rustix` alone had moved six crates from
> `windows-sys` 0.61.2 to 0.52.0 (all accept `>=0.52, <0.62` and cargo reuses the 0.52 that
> `ring` needs); the lock keeps them on 0.61.2. Major bumps left on purpose: `json-patch` 5,
> `tower-http` 0.7 and `yaml-rust2` 0.13 would add a duplicate next to the version
> `openstack-sdk-image`, `leptos_axum` / `reqwest` and `config` use; `base64` 0.23 and `sha2`
> 0.11 remove nothing (both lines stay through axum/leptos and ssh-key); `minijinja` 3 is
> optional and needs the download templates rechecked.
> **Formatting**: measured on 57.9k lines, `cargo fmt` gives 85.6k at width 100 (1661 lines
> still over, inside macros), 78.6k at 120 (898) and 73.5k at 140 (500); the user chose
> **120**. `rustfmt.toml` is `edition = "2024"`, `max_width = 120`. The reflow is its own commit
> (`91338f3`, 69 files, no other change; both clippy variants clean, nextest 582/582, the
> `every_action_has_a_dry_run_test` scan still matches since rustfmt never splits a path) and is
> listed in `.git-blame-ignore-revs`. AGENTS.md: `cargo fmt` / `cargo fmt --check` in §2's
> command list, "run `cargo fmt`" as item 1 of the code checklist, a **CI** paragraph, and the
> §7 rule "format with `cargo fmt`, never by hand" with the `blame.ignoreRevsFile` setup.
> **CI**: `.github/workflows/ci.yml` on push to `main` and pull requests, read-only token,
> superseded runs cancelled; six jobs: `fmt`, `clippy-ssr`, `clippy-hydrate` (adds the wasm32
> target), `test` (nextest via `taiki-e/install-action`), `markdown` (`pip install
> rumdl==0.3.2`, same as local), `deny` (`EmbarkStudios/cargo-deny-action@v2`). Toolchain
> `dtolnay/rust-toolchain@stable`, `Swatinem/rust-cache@v2` keyed per job. README has the CI
> badge. Not verified: the first GitHub run (it starts on the next push). Left to the user:
> require the six checks on `main` in branch protection once that run is green. Later, if
> wanted: a nightly `cargo leptos build --release` job, and pinning actions to commit SHAs.

**Goal.** Found by the 2026-11-11 maintainability assessment. The tree has no `rustfmt.toml`
and `cargo fmt` is not in AGENTS.md §2, so every edit is formatted by hand: `cargo fmt --check`
reports 3039 hunks at the default width, 1851 at 160 columns and 1379 at 200, and 651 source
lines exceed 160 columns. There is also no CI: `.github/` holds only the issue templates, so the
two clippy variants, the tests and the Markdown lint run only when a session remembers to.
Expected: one formatting standard the tool enforces, and a GitHub Actions run on every push and
pull request that fails on a warning, a failing test or a Markdown lint error.

**Implementation.**

1. **Width.** Measure how the code reads at 120 and 140 (`cargo fmt --check -- --config
   max_width=N | grep -c "^Diff in"` plus a look at `view!` bodies and the `translations!`
   table, which rustfmt leaves alone inside macros). Write `rustfmt.toml` with `max_width`,
   `edition = "2024"` and nothing else unless a `view!` block forces `use_small_heuristics`;
   note the choice in AGENTS.md §7.
2. **One formatting commit** with no other change (`cargo fmt`, then both clippy variants and
   `cargo nextest run --features ssr` to prove nothing moved semantically; the
   `every_action_has_a_dry_run_test` scan reads `actions.rs` as text, so check it still finds
   every variant after reflow). Commit it alone so `git blame` can skip it
   (`.git-blame-ignore-revs` with that SHA, mentioned in AGENTS.md).
3. **AGENTS.md §2**: `cargo fmt --check` joins the "whenever you add or change code" list, and
   §7 gets the rule "format with `cargo fmt`, never by hand".
4. **CI**: `.github/workflows/ci.yml` on `push` to `main` and `pull_request`. Jobs: `fmt`
   (`cargo fmt --check`), `clippy-ssr` and `clippy-hydrate` (the two §2 commands; the latter
   needs `rustup target add wasm32-unknown-unknown`), `test` (`cargo-nextest` via
   `taiki-e/install-action`, `cargo nextest run --features ssr`), `markdown` (`rumdl check .`,
   installed with `pip install rumdl` or its release binary). Toolchain: stable, pinned with
   `dtolnay/rust-toolchain`; cache with `Swatinem/rust-cache` keyed per job. `cargo leptos
   build --release` is left out at first (slow; the `Dockerfile` already covers the release build)
   and can join later as a nightly job. Tests touch no network (§7), so no secrets are needed;
   the `logs/` dir and `moonlight.conf` are git-ignored, nothing cloud-specific reaches CI.
5. **Branch protection** is the user's call: suggest requiring the `ci` checks on `main` once
   the first run is green. README gets the status badge.

## 106. Split the four giant files: `model.rs`, `ops.rs`, `actions::apply`, and the test modules

> ✅ **Done.** 2026-11-11, one commit per step plus the parser merge. None of the four is left
> with a file over 1600 lines (they were 9170, 11 690, 10 131 and 8425 after item 105's
> reformat); every `crate::model::X`, `ops::x`, `actions::x` and `mapping::x` path still
> resolves, so no caller changed. Still over AGENTS.md §7's ~1500 lines, outside this item:
> `server/fetch.rs` (4755), `components/dialog.rs` (2579), `i18n.rs` (2387), `pages/admin.rs`
> (1948), `components/hot.rs` (1875).
>
> **Step 1**: `src/model.rs` (9170 lines after item 105's reformat) is now `src/model/`, 18 files,
> the largest `action.rs` (1487) and `mod.rs` (1123: `ProjectRef`/`SessionInfo`, `Capabilities` and
> `needs`, `AppError`, paging, `check_id_tests`, and a `pub use` of every submodule, so no caller
> changed). Files: `action` (`OsAction`, its two `impl` blocks joined), `admin`, `alarm`, `choice`,
> `compute`, `detail`, `firewall`, `heat`, `identity`, `keymgr`, `lb`, `network` (with QoS),
> `quota`, `topology`, `usage`, `volume`, `write`; each test module sits in the file it tests (52
> `#[test]` before and after). The `impl` blocks of `FirewallPolicyRow`, `LbListenerSpec` and
> `LbPoolSpec` already sat with their structs.
>
> **Step 2**: `src/components/ops.rs` (11 690 lines) is now `src/components/ops/`, 20 files, the
> largest `instances.rs` (1174). `mod.rs` keeps the imports, `req`, `num_u32`, `Op`, `allowed`,
> `bulk`, `bulk_delete` and their two tests, and `pub use`s every file. Files by banner: `instances`
> (with `launch_tests`), `images`, `volumes`, `networks`, `routers`, `security_groups`,
> `floating_ips` (with port forwarding, which sat under Octavia), `admin_compute` and
> `admin_storage` (Admin › Compute was 1731 lines with its tests), `trunks`, `firewall`, `qos`,
> `octavia` and `octavia_parts` (listeners, pools, members, monitors, L7; 1734 lines together),
> `quotas`, `alarms`, `key_manager`, `stacks`, `identity`. The 3300-line test module was split by
> which ops functions each test calls; helpers used by several files (`vals`, `dialog_of`,
> `instance`, `volume`) live in `ops/testing.rs` (`#[cfg(test)]`). 25 private helpers used across
> files became `pub(super)`. Done by a script (top-level items assigned by banner range, tests by
> the names they reference); a sorted line diff against the old file shows only the banners,
> `pub(super)`, rustfmt rewraps of those lines, and the new `mod tests` wrappers and imports. 75
> tests before and after.
>
> Both steps: both clippy variants clean, `cargo fmt --check` clean, nextest 588/588. AGENTS.md (§3,
> the recipes, §7's ~1500-line rule) and ARCHITECTURE.md name the new directories. Not measured: the
> WASM bundle size (needs a release `cargo leptos build`; pure moves).
>
> **After step 2** (own commit): the four numeric parsers (`num_u32`, `num_req`, `u16_of`, `u32_of`)
> are one `num_of::<T: TryFrom<i64>>` in `ops/mod.rs` (`num_req` keeps only the *required* check on
> top of it), tested by `num_of_rejects_what_does_not_fit_the_type`. A port that does not fit a
> `u16` now says `Port: ?` like every other number field, not `Port: 1-65535` (the model's
> `validate` still names the range for 0). Not a method on `Values` as planned: it needs the label
> and language. Nextest 589/589.
>
> **Step 3**: `src/server/actions.rs` (10 131 lines; `apply` alone 3800) is now
> `src/server/actions/`, 17 files, the largest `network.rs` (1355). `mod.rs` (1258) keeps `Exec`,
> `JsonRequest`, the shared helpers, `revoke_token`, `batch` and `apply`, now a dispatcher of one
> line or so per variant: 212 block arms became `pub(super) async fn`s named after the variant
> (`compute::server_reboot(x, id, hard)`), the 7 one-liners stay inline. Files: `admin`,
> `admin_volume`, `compute` (with `launch`), `image`, `block_storage`, `network` (with
> `create_subnet`, `create_rule`), `router`, `firewall`, `qos`, `keymgr`, `heat`, `alarm`,
> `octavia`, `l7`, `identity`. Parameters are the variant's fields by reference, `&String` /
> `&Vec<T>` / `&Box<T>` narrowed to `&str` / `&[T]` / `&T` (so 122 `.as_str()` and 5 `.clone()` were
> rewritten); the 4 arms with more than 6 fields carry `#[allow(clippy::too_many_arguments)]`. The
> match stays exhaustive, so a new variant still fails to compile until it has an arm. Helpers used
> by one file moved there (the Octavia macros, stack, secret, image and metadef helpers). The
> dry-run tests split by the variants they dry-run; `dry`, `dry_err`, `assert_paths_checked` and the
> other shared helpers live in `actions/testing.rs`. `every_action_has_a_dry_run_test` now reads
> every `.rs` file of the directory at test time and searches each one's `mod tests`; checked by
> hiding one variant behind a type alias, which made it fail. Done by a script; a token-level diff
> against the old file shows nothing removed but those rewrites and the `include_str!`. 81 tests
> before and after; nextest 589/589.
>
> **Step 4**: `src/server/mapping.rs` (8425 lines, 3500 of them one test module) is now
> `src/server/mapping/`, 16 files, the largest `network.rs` (1563, 25 tests). Over 3000 lines
> without its tests, so the mappers were split too, along their `// --- X ---` banners: `identity`,
> `compute`, `image`, `volume`, `network` (with trunks and QoS), `choices` (the launch wizard tables
> and every other picker), `quota`, `firewall`, `keymgr`, `heat`, `octavia`, `alarm`, `admin`;
> `mod.rs` keeps the small JSON helpers, `kv_pairs`, `ref_id`, `next_offset`, `utc_rfc3339`. Tests
> were split by the mappers they call; `server_fixture`, `flavors`, `images_fixture` and `octavia`
> live in `mapping/fixtures.rs`. Same script as step 2; a token-level diff against the old file
> removes nothing. 116 tests before and after.
>
> Not done, on purpose: (1) moving the request-body builders (`FirewallRuleSpec::body`,
> `AlarmSpec::body`, `QosRuleSpec::body`, `SubportSpec::body`) out of the model. The browser calls
> them to validate before submitting (`ops/firewall.rs`, `alarms.rs`, `qos.rs`, `trunks.rs`), and
> validation is interleaved with building, so it means rewriting each into `validate` + builder, not
> a move; the gain, a few `json!` calls in the WASM bundle, was not measured. A new item if it is
> ever worth it. (2) Shrinking the inline `"id": "s1"` payloads of the mapping tests against the
> fixtures (optional in the plan). (3) Measuring the WASM bundle before and after (needs two release
> `cargo leptos build`s): every step is a move, and the only code change on the client side is
> `num_of`.
>
> Verified after every commit: both clippy variants, `cargo fmt --check`, nextest (588, then 589
> with the `num_of` test), `rumdl check`.

**Goal.** Also from the 2026-11-11 assessment. Four files hold 26 000 of the 58 000 lines:
`src/model.rs` (7152), `src/components/ops.rs` (6988), `src/server/mapping.rs` (6188) and
`src/server/actions.rs` (5414). Each is many modules glued together, with section banners
already marking the seams, and their tests sit far from the code they guard: `model.rs` ends in
twenty `#[cfg(test)]` modules, `ops.rs` has a 1477-line test module in the middle with the Key
Manager and Identity dialogs after it, and `mapping.rs` and `actions.rs` each end in one
2100-line test module. `actions::apply` alone is a 2132-line function with 219 match arms
(`src/server/actions.rs:883`), so every new write grows one match. Expected: no source file
over ~1500 lines, each with its own tests, every `crate::model::X` / `ops::x` / `actions::x`
path still valid so callers do not change.

**Implementation.** Mechanical moves only, one file per commit, no behaviour change; both clippy
variants and `cargo nextest run --features ssr` green after each. Do item 105 first so the moves
are not mixed with reformatting.

1. **`model.rs` → `src/model/`**: `mod.rs` keeps the `//!` header, the shared items
   (`Plugin`/capabilities 40-305, `AppError` and paging 306-744) and `pub use` of every
   submodule, so 55 importing files keep `crate::model::X`. Submodules by banner: `compute`,
   `identity`, `network`, `firewall` (1440), `heat` (1663), `alarm` (1917), `keymgr` (2204),
   `lb` with QoS (2439), `quota` (3316), `admin` (3618), `action` (`OsAction` and both `impl`
   blocks, 4143-5400 and 6340: join them), `choice` (5401), `topology` (5596), `usage` (5984).
   Each test module (5937-7152) moves into the submodule it tests (`capability_tests` → `mod.rs`
   or `caps.rs`, `quota_tests` → `quota.rs`, …). While there: move `impl FirewallPolicyRow`,
   `impl LbListenerSpec`, `impl LbPoolSpec` next to their structs; the request-body builders
   (`FirewallRuleSpec::body`, `AlarmSpec::body`, `QosRuleSpec`, 38 `json!` calls that compile
   into WASM) move to `actions.rs` in step 3, leaving `validate` in the model (§3 says bodies
   belong to actions).
2. **`ops.rs` → `src/components/ops/`**: `mod.rs` with the `req` / `num_*` helpers, `Op`,
   `allowed`, `bulk` and `pub use`; one file per banner (`instances` 25-766, `images` 768-1142
   with key pairs and server groups, `volumes` 1144-1576, `networks` 1578-1923, `routers`
   1925-2168, `security_groups`, `floating_ips`, `admin` 2343-2982, `trunks`, `firewall`,
   `qos`, `octavia` 3502-4456, `quotas`, `alarms`, `key_manager` 6302-6681, `identity` 6683-).
   The test modules at 4752, 6229, 6576 and 6608 split by the function they call. 18 consumers
   import `components::ops`, none changes. Merge the four numeric parsers (`num_u32` 16,
   `num_req` 2347, `u16_of` 3505, `u32_of` 3513) into one `Values::num::<T>` while they are
   being moved.
3. **`actions.rs` → `src/server/actions/`**: `mod.rs` keeps `Exec`, `dry()`, the request
   helpers and macros (147-239), and `apply` as a thin dispatcher: each arm becomes an
   `async fn` in `compute.rs`, `block_storage.rs`, `network.rs`, `octavia.rs`, `identity.rs`,
   `heat.rs`, `keymgr.rs`, `admin.rs`, as `launch` / `create_subnet` / `create_rule`
   (3048-3259) already are. `every_action_has_a_dry_run_test` (3316) scans
   `include_str!("actions.rs")` for variant names: make it concatenate the test modules of
   every submodule (an `include_str!` per file, or a `tests/` submodule that owns all dry-run
   tests and is the one file scanned). The dry-run tests (3260-5414) split per service with the
   arms they exercise.
4. **`mapping.rs`**: split the 2100-line test module (4082-6188) per service next to the
   mappers, and move its `server_fixture()` / `flavors()` / `octavia()` helpers into a
   `mapping/fixtures.rs` shared by all of them (60 inline `"id": "s1"` literals and 417 `json!`
   blocks can shrink against it). Splitting the mappers themselves is optional; do it if the
   file is still over 3000 lines after the tests leave.
5. **Docs**: ARCHITECTURE.md's module tree (around line 102) and AGENTS.md §3 list the new
   directories; §7 gets "a file over ~1500 lines gets split along its banners".
6. **Verify**: `git diff --stat` shows only moves and `pub use` lines (`git diff -M --stat`
   should show renames for the pure moves); test counts before and after match (nextest prints
   them); the WASM bundle size does not grow (`target/front/...wasm` before/after).

## 107. HTTPS listener: `[server] tls_cert_file` / `tls_key_file`, reloaded on renewal

> ✅ **Done.** Built as planned below (2026-11-11). `settings.rs::Server` (`[server]`,
> first field of `Settings`) with `tls_files()`, and `MOONLIGHT_TLS_CERT_FILE` /
> `MOONLIGHT_TLS_KEY_FILE` in `ENV`. `server/listen.rs`: `Tls::load`, `reload_if_changed`,
> a `Resolver` (`ResolvesServerCert` over `RwLock<Loaded>`, SHA-256 of both files) and
> `serve` (accept loop, 10 s handshake timeout, hyper-util `auto::Builder` with upgrades); the
> reload task (`RELOAD_EVERY`, 60 s) is started by `serve`. `main.rs` picks `listen::serve` or
> `axum::serve` and logs `https://` or `http://`. New dependencies `rustls`, `tokio-rustls`,
> `hyper-util` (already in `Cargo.lock`; `cargo deny check` ok, no new duplicates); `tokio`
> gains `net` and `io-util`. Fixtures in `src/server/testdata/tls/` (test CA plus leaves `a`
> and `b`, P-256 PKCS#8; the README there has the `openssl` commands to regenerate them).
> Docs: CONFIGURATION.md (two rows in *Core settings* and an *HTTPS* section),
> `moonlight.conf.example` (`[server]`, commented), README *Container image*, SECURITY.md
> (checklist item *Encrypt every hop*, *HTTPS listener* row), ARCHITECTURE.md. Tests: 5 new
> (`tls_needs_both_files_or_neither`; `listen`: a pair loads, bad pairs name the file,
> reload swaps only a changed valid pair, end to end over a real TLS client with a reload);
> 594/594 pass, both clippy variants clean.
> **Real binary checked** (debug build, `moonlight.conf`, port 3443, GETs to `/login` only):
> `200` over HTTP/2 and HTTP/1.1 with `--cacert src/server/testdata/tls/ca.pem`; plain HTTP and
> an untrusted client both refused; after copying `b` over the files, `TLS certificate
> reloaded` was logged within 60 s and new connections got leaf `b`; a mismatched pair
> (`a.pem` and `b.key`) logged a `warn` naming the key file and kept `b`. On porygon the binary
> only builds with `CARGO_PROFILE_DEV_DEBUG=0`: with debug info rustc needs more than the free
> 14 GB and earlyoom kills it. **Container checked** (`podman build`, release, 9 min; run with
> `--userns=keep-id:uid=10001,gid=10001`, the pair mounted as a directory at
> `/etc/moonlight/tls` and the two variables set): `Moonlight on https://0.0.0.0:3000`, the same
> results as above (HTTP/2 and HTTP/1.1 `200`, the release WASM `200` brotli, plain HTTP and an
> untrusted client refused, reload to `b` within a minute, mismatched pair kept `b` with a
> `warn`). The build context must leave out `logs/` (owned by uid 10001, unreadable, and not in
> `.containerignore`); a copy of the tree without it worked. Step 6 (`moonlight-deploy`) is that
> repository's change, not this one's.
> **Found on the way, not this item:** Moonlight installs no SIGTERM handler, so as PID 1 in a
> container it ignores the signal and `podman stop` (and a pod's termination) waits for
> SIGKILL: 10 s with podman, `terminationGracePeriodSeconds` (30 s) on OpenShift, plain HTTP
> too. A graceful shutdown (stop accepting, drain, exit) is worth an item of its own.

**Goal.** The OpenShift deployment (`moonlight-deploy`) needs end-to-end encryption: no
plaintext between the router and the pod. Today the binary speaks only plain HTTP (SECURITY.md,
*Deployment checklist*), so an edge Route leaves the router → pod hop in clear. RHOSO itself
terminates TLS inside each pod (httpd) behind `reencrypt` Routes, with cert-manager
certificates; Moonlight should fit the same pattern. Decided with the user (2026-11-11): TLS in
the Moonlight process itself (no sidecar), with the certificate from **OpenShift's service CA**
(`service.beta.openshift.io/serving-cert-secret-name` on the Service), which the router
trusts for `reencrypt` without a `destinationCACertificate`. The service CA renews the Secret
on its own and nothing restarts the pods, so Moonlight must pick up a renewed certificate by
itself. Plain HTTP stays the default (dev server, Podman behind a proxy).

**Implementation.**

1. **Settings.** New `[server]` section (`settings.rs::Server`, first field of `Settings`;
   the name also suits the pending `[server] base_path`): `tls_cert_file` (PEM chain, leaf
   first) and `tls_key_file` (PKCS#8, PKCS#1 or SEC1). `Server::tls_files()` returns
   `Ok(Some((cert, key)))`, `Ok(None)` when both are unset or blank, and an error naming the
   missing one when only one is set, so a typo can't fall back to plain HTTP. Environment:
   `MOONLIGHT_TLS_CERT_FILE`, `MOONLIGHT_TLS_KEY_FILE` in `ENV`. The listen address stays
   Leptos's (`LEPTOS_SITE_ADDR`).
2. **Dependencies**, all already in `Cargo.lock` through `reqwest` (so `cargo deny` sees no
   new crate, but run it): `rustls` 0.23 (`default-features = false`, `std`, `tls12`,
   `aws_lc_rs`: the provider the tree already uses; don't add `ring`), `tokio-rustls` 0.26
   (`tls12`, `aws_lc_rs`), `hyper-util` 0.1 (`server-auto`, `service`, `tokio`, `http1`,
   `http2`); `tokio` gains `net` and `io-util` (the latter for the test client). All under the
   `ssr` feature. PEM parsing uses `rustls::pki_types::pem::PemObject` (no `rustls-pemfile`).
3. **`server/listen.rs`.** `Tls::load(cert, key)` parses both files and builds a
   `CertifiedKey::from_der` (which checks the key matches the leaf); errors name the file at
   fault and never include key bytes. A `ResolvesServerCert` holding
   `RwLock<Arc<CertifiedKey>>` serves the current pair, so the `ServerConfig` is built once
   (`builder_with_provider(aws_lc_rs)`, safe default versions, no client auth, ALPN `h2` and
   `http/1.1`). `reload_if_changed()` re-reads the files, compares a SHA-256 of both (the key
   is not kept for comparison) and swaps only a changed **valid** pair; a half-written or
   mismatched pair is logged at `warn` and the current certificate stays. A task calls it every
   60 s (`RELOAD_EVERY`, `MissedTickBehavior::Delay`) and logs a reload at `info`. Connections
   already open keep the old certificate. `serve(listener, app, tls)`: accept loop
   (`set_nodelay`, back off 100 ms on accept errors such as `EMFILE`), handshake under a 10 s
   timeout, then `hyper_util::server::conn::auto::Builder::serve_connection_with_upgrades`
   with `TowerToHyperService::new(router)`. Handshake failures and closed connections are
   `debug` (scanners, TCP probes). Nothing uses `ConnectInfo`, so `axum::serve`'s make-service
   isn't needed.
4. **`main.rs`.** After the router is built: `settings.server.tls_files()` → `Tls::load`;
   errors exit with `configuration error: …` like the others. Log `Moonlight on https://…`
   or `http://…`, then `listen::serve` or `axum::serve`.
5. **Docs.** `CONFIGURATION.md` (both keys in the environment table and a `[server]`
   section), `moonlight.conf.example` (`[server]`, commented), README *Container image* (TLS
   bullet: either a proxy, or mount a certificate and set the two keys), SECURITY.md (replace
   "the binary speaks plain HTTP" in the checklist; the *Web security* notes), ARCHITECTURE.md
   (*Configuration and logging*: the reload). `[session] secure_cookies` and HSTS are
   unchanged.
6. **Deployment** (`moonlight-deploy`, once this ships): annotate the Service
   `service.beta.openshift.io/serving-cert-secret-name: moonlight-tls`, port `https` 8443 →
   container 3000; mount the Secret (`tls.crt`, `tls.key`) as a directory, never with
   `subPath`, or renewals never reach the pod; set the two keys in the ConfigMap; Route
   `termination: reencrypt`; probes `scheme: HTTPS` (the kubelet doesn't verify the
   certificate).

**Tests.** `settings.rs`: both-or-neither, blank = unset, the two variables. `listen.rs`, with
fixtures in `src/server/testdata/tls/` (a test CA and two `localhost` leaves `a`, `b`, signed
by it, valid for 100 years, keys committed and labelled throwaway in a README there). A
self-signed leaf doesn't work: rustls refuses a CA certificate as the server's
(`CaUsedAsEndEntity`), so the leaves need `basicConstraints=CA:FALSE` and
`extendedKeyUsage=serverAuth`, and the CA key is deleted after signing. Cases: a matching pair
loads; another certificate's key, a missing file, a file without a certificate and a
certificate given as key each fail and name the file; reload returns `false` for unchanged
files, `true` and the new leaf after swapping to `b`, and keeps `b` when the files become a
mismatched pair or the key disappears; end to end, `serve` on `127.0.0.1:0` with a one-route
router, a `tokio-rustls` client trusting only the test CA gets `200` and leaf `a`, then leaf
`b` on a new connection after a reload. Then a real `cargo leptos build --release` and the
container started with a mounted pair.

**Open questions.** None. Out of scope: client certificates (mTLS), OCSP stapling, listening
on HTTP and HTTPS at once.

## 108. Graceful shutdown on `SIGTERM`: stop accepting, drain open requests, flush the log

**Goal.** Moonlight installs no signal handler. As PID 1 in a container the kernel then
ignores `SIGTERM`, so `podman stop` waits 10 s and kills it, and on OpenShift every rollout,
scale-down or node drain waits the pod's whole `terminationGracePeriodSeconds` (30 s) before a
`SIGKILL` (measured on item 107's image, 2026-11-11, plain HTTP and HTTPS alike). The kill
cuts whatever is in flight: a server function half-way through its OpenStack calls (a batch
chunk of item 87 that sent two of its five writes, with the browser told nothing), a streamed
image upload (roadmap 45), and the last lines of a `[log] file`, which item 81 left noted: the
appender's guard is only dropped when `serve` returns. On `SIGTERM` (and `SIGINT`, for a
terminal) Moonlight should stop accepting connections, let open requests finish within a
deadline, close idle keep-alive connections, flush the log and exit 0. Not a Horizon
behaviour (Apache/mod_wsgi does it for Horizon); P2 because the OpenShift deployment
(`moonlight-deploy`) restarts pods on every config change.

**Implementation.**

1. **The signal.** `tokio` gains the `signal` feature. A `listen::shutdown_signal()` future
   resolves on `SIGTERM` (`tokio::signal::unix::signal(SignalKind::terminate())`) or
   `ctrl_c()`, and logs `shutting down (SIGTERM): no new connections, draining` at `info`.
2. **One entry point.** Move the choice now in `main.rs` (`listen::serve` or `axum::serve`)
   into `listen::run(listener, app, tls: Option<Arc<Tls>>, shutdown: impl Future)`, so both
   paths drain the same way and are testable without `main`. `main.rs` passes
   `shutdown_signal()` and returns after `run`, which drops `_log_guard` and flushes the file.
3. **Plain HTTP.** `axum::serve(…).with_graceful_shutdown(shutdown)`: axum stops accepting and
   waits for every connection, with no limit of its own, so `run` races it against the deadline
   (below) once the signal has fired.
4. **HTTPS** (`listen::serve`). `tokio::select!` the accept loop against `shutdown`; each
   connection is registered with `hyper_util::server::graceful::GracefulShutdown`
   (`hyper-util` feature `server-graceful`, already in the crate) via `watch(conn)`, which on
   `shutdown()` sends HTTP/2 `GOAWAY` and closes idle HTTP/1.1 keep-alive connections after
   their current response. Handshakes still in progress are dropped. The reload task ends with
   the runtime.
5. **The deadline.** `DRAIN_TIMEOUT` = 25 s: above `os::REQUEST_TIMEOUT` (20 s), so every server
   function can finish, and below OpenShift's default 30 s grace, so Moonlight exits before the
   `SIGKILL`. When it runs out, log at `warn` how many connections were still open (uploads,
   most likely) and exit anyway. Then `Moonlight stopped` at `info`.
6. **Docs.** ARCHITECTURE.md (*Configuration and logging*: shutdown and the log flush),
   README *Container image* (`podman stop` returns at once; a pod's grace period must stay above
   25 s), SECURITY.md known limitation 4 if the wording about held connections changes, and item
   81's note (the log loss is fixed). `moonlight-deploy`: a `preStop` sleep of a few seconds so
   the router drops the endpoint before Moonlight stops accepting (Kubernetes removes the
   endpoint and sends `SIGTERM` at the same time).

**Tests** (`listen.rs`, with a `oneshot` as the shutdown future and a short deadline). Plain
and TLS: a request whose handler sleeps 300 ms, started before the shutdown fires, still gets
`200`; a connection opened afterwards is refused; `run` returns. Deadline: a handler that never
finishes makes `run` return after the (shortened) timeout. Then the container: `podman stop`
returns in about a second with `shutting down` and `Moonlight stopped` in `podman logs`, and a
`[log] file` keeps its last line.

**Open questions.** None. Decided with the user (2026-11-11): the 25 s deadline is a constant,
not a setting; make it one (`[server] shutdown_timeout`) only if long uploads behind a longer
grace period ever need it.

## 109. Admin › Flavors: *Metadata* as *Yes* / *No*, the extra specs in a popover on the *Yes*

> ✅ **Done** (2026-11-13). `pages/admin.rs::flavor_columns`: *Metadata* shows *Yes* / *No*
> (`has_metadata`, sortable) and *Flavor Name* renders the new `widgets::SpecsPopover` (title
> *Metadata: name*, a `dl.kv.mini.specs` of `key` / `value` in mono; a plain name when there are no
> specs). `specs_cell` is unchanged for the other admin tables. The placement of `FlavorPopover`
> moved into `widgets::popover_style` (pure, tested) and `place_popover` (now `try_set`), shared by
> both; `InfoTip` keeps its own (it opens to the right). CSS: `.kv.mini.specs` lets long keys wrap.
> `flavor_search` still matches the specs. Tests `flavor_metadata_is_yes_no_and_still_searchable`
> and `popovers_open_below_or_above_and_stay_on_screen`. **Browser** (ttcp-dev, admin2, dark,
> English): 213 flavors, 210 *Yes* each with a card and 3 *No* without one, no mismatch; rows
> 63 px at most; the filter `CUSTOM_NVIDIA_H100` finds the 4 GPU flavors by a hidden spec;
> hovering `GH3.16-128.c4g` shows its 11 specs. Not checked: Spanish, light mode.
>
> **Changed after review** (2026-11-13, the user): the card opens from the *Yes* in *Metadata*, not
> from the name (`SpecsPopover` takes a `label` and the flavor `name` for the title; the name is
> plain text again), and is wider: `.popover.specs-card` 300–460 px (the flavor card stays at
> 360). `popover_style` takes the card's width (`POPOVER_W`, `SPECS_POPOVER_W`) so a card near the
> right edge is pulled back by its own width. Checked in the browser: 210 cards on *Metadata*, 0
> on the names; the `GH3.16-128.c4g` card opens below its *Yes*, inside the window, with the
> longest key and its value on one line.

**Goal.** Admin › Compute › Flavors lists every extra spec of a flavor in the *Metadata* column,
one `key=value` per line, so flavors with many specs (`hw:*`, `aggregate_instance_extra_specs:*`,
`quota:*`) make their rows tall and the table hard to scan. Horizon's *Metadata* column only says
*Yes* or *No*. Do the same: the cell shows *Yes* when the flavor has extra specs and *No* when it
has none. When it has some, hovering (or focusing) the *Yes* opens a popover, like the
flavor popover on the Instances list (item 9), titled with the flavor's name and listing its
extra specs as `key = value` pairs. Flavors without extra specs show a plain *No*, with no dotted
underline and no popover.

**Implementation.**

- `src/pages/admin.rs::flavor_columns`: the `K::Metadata` column renders `K::Yes` / `K::No`
  from `f.extra_specs.is_empty()` (sortable, so flavors with specs can be grouped). Do not
  change `specs_cell`: group types, host aggregates, volume types and QoS specs keep listing
  their specs. The *Yes* itself is the popover's trigger; the name stays plain text.
  `flavor_search` keeps matching on the
  specs, so filtering by `hw:cpu_policy` still finds the rows even though the specs are hidden.
- `src/components/widgets.rs`: `FlavorPopover` and `InfoTip` each copy the same
  `position: fixed` placement (`place` closure, flip upwards near the bottom of the viewport).
  Extract it into a small helper or a generic `Popover { label, title, body }` component and
  build `FlavorPopover` on it, then add the admin one (`SpecsPopover`, or the generic component
  called from `admin.rs` with a `dl.kv.mini` of the specs). Key and value in `mono small`; long
  values wrap (the card is wider than the flavor card, up to 460 px). The ID for
  `aria-describedby` from the flavor ID (`specs-{id}`), unique per row.
- CSS (`style/`): reuse `.popover-host`, `.popover`, `.popover-title`, `.kv.mini`; nothing new
  is expected beyond, perhaps, `word-break` on long spec values.
- i18n: `K::Yes`, `K::No`, `K::Metadata` (also the popover title, e.g. *Metadata:
  m1.large*) already exist in both languages.
- Read-only: no `OsAction`, no new server function (`list_admin_flavors` already returns
  `FlavorRow.extra_specs`). *Update Metadata* in the row menu is unchanged and still edits them.
- Tests: a unit test next to the code if the Yes/No choice lives in a plain function (e.g.
  `has_metadata(&FlavorRow)`), and the widget's placement helper if it is extracted. Browser
  check in dry-run: a flavor with specs shows *Yes* and the popover on hover, near the bottom of
  the page it opens upwards, a flavor without specs shows *No* and no popover; the search box
  still finds a flavor by one of its spec keys; Spanish and dark mode.

**Open questions.** None. The Instances flavor popover keeps hiding extra specs (item 12):
this item only changes the Admin table.

## 110. *Associate Floating IP*: a filter box in the port dropdown

> ✅ **Done** (2026-11-13), as a search box (the reading in *Open questions*; listing fewer
> ports was not asked for). `select.rs::Combo` has a `search` prop (`shows_search(search, len)`:
> always, else from `SEARCH_FROM`); `dialog::Field::searchable()` passes it from `Kind::Select`.
> Set on the three port pickers: `floating_ip_items`, `admin_floating_ip_items` and
> `associate_ip_dialog`. Not on *Floating IP* nor the network-name label (left as ideas). Tests:
> `short_lists_get_a_search_box_only_when_asked` and asserts in the two dialog tests.
> **Browser** (ttcp-dev, Admin › Floating IPs, nothing submitted): an owner with a single port shows
> *Filter…*, focused; `qaimage` and `10.10.0` keep it, `zzz` gives *No matching items*, Esc closes.
> Project › Floating IPs and the instance menu not seen: project admin2 has no floating IPs nor
> instances (same `Field` flag, covered by the tests).
>
> **Port forwarding too** (2026-11-13, asked by the user): the *Internal IP Address* picker of
> *Add / Edit Rule* (`port_forwarding_dialog`, `ChoiceSet::ForwardablePorts`) is `.searchable()`;
> test `port_forwarding_port_picker_has_a_search_box`. Not seen in the browser: admin2 has no
> floating IP to open the *Port Forwarding* tab of.

**Goal.** Associating a floating IP means finding one port among the project's instance ports:
*Project › Floating IPs › Associate*, the instance menu's *Associate Floating IP* and Admin ›
Floating IPs' *Associate*. Each has a *Port to be associated* dropdown. The custom dropdown
(`components/select.rs::Combo`, item 4) only shows its search box when the list has at least
`SEARCH_FROM` (8) options, so on most projects the user scrolls a bare list of
`instance: 10.0.0.12` labels. In these dialogs the dropdown always opens with a filter box at
the top, focused, that narrows the ports as the user types (instance name, IP address), with the
usual *No matching items* when nothing fits. Horizon's *Manage Floating IP Associations* has a plain
`<select>`, so this goes beyond parity: it is what makes the dialog quick on a large project.

**Implementation.**

- `components/select.rs::Combo`: a new optional prop `search: bool` ("always show the search
  box"); `searchable` becomes `search || len >= SEARCH_FROM`. Every other combo keeps today's
  behaviour. `filter_choices` (every term, case-insensitive, on the label) is reused as is.
- `components/dialog.rs`: a `Field` flag (`searchable: bool`, builder `.searchable()`, next to
  `.required()`), passed to the `<Combo>` that `Kind::Select` renders (around line 1480).
- Set `.searchable()` on the three port fields: `components/ops/floating_ips.rs`
  (`floating_ip_items`, `Source::Set(ChoiceSet::AssociablePorts)`; `admin_floating_ip_items`,
  `ChoiceSet::AllAssociablePorts`) and `components/ops/instances.rs::associate_ip_dialog`
  (`ChoiceSet::AssociablePorts` keyed by the server). Consider the same on its *Floating IP*
  field (`ChoiceSet::FreeFloatingIps`), which has the same problem on projects with many IPs.
- What the filter can match is the label: `server/mapping/choices.rs::label_port` builds
  `instance: ip` (the port's name or ID when no instance). Adding the network name
  (`instance: ip (network)`) would let the user filter by network; that needs the network names
  in `fetch.rs`'s `AssociablePorts` / `AllAssociablePorts` arms (`net_lookups`, one more call
  for the project set; every project's networks for the admin one). Decide when doing it.
- Read-only change to the dialog: `OsAction::FloatingIpAssociate` and its request are unchanged.
- Tests: `Combo`'s choice is a plain expression; put it in a function (`shows_search(force,
  len)`) and test it in `select.rs`. Dialog tests assert the flag on the three port fields
  (`floating_ips.rs` tests already match on `d.fields[0].kind`). Browser check in dry-run on a
  project with fewer than 8 ports: the box shows, typing part of an instance name or an IP
  narrows the list, ↑/↓ and Enter still pick, Esc closes; do not submit.

**Open questions.** "A filter of the ports available" read as a search box in the dropdown. If
the request was instead to *list* fewer ports (only those the floating IP's pool reaches, as the
admin dialog already does through `owned_port_choices`), the project dialogs need the
`AllAssociablePorts`-style per-pool keys for the project's own ports. Confirm with the user.

## 111. *Create Application Credential*: *Expiration Date* and *Expiration Time* on one row

> ✅ **Done** (2026-11-13). `.half()` on both fields in `ops/identity.rs::create_app_credential_dialog`
> and `ops/key_manager.rs::store_secret_dialog`; the help stays under the time (it read well
> there). Test `expiration_date_and_time_share_a_line` (both dialogs). **Browser** (ttcp-dev,
> dark): both dialogs put the two fields on one row (283 px each); the calendar and the time
> picker open inside the dialog; at 490 px wide they stack. Not checked: Spanish.

**Goal.** In Identity › Application Credentials › *Create Application Credential*, *Expiration
Date* and *Expiration Time* take a full row each, although they are one value (the expiry, in
UTC) and each control is narrow. Put them side by side, date on the left and time on the right,
so they read as one setting and the dialog is shorter. Below 520 px (phones) they stack again,
as every half field does. Key Manager's *Store Secret* has the same pair and gets the same
layout.

**Implementation.**

- `src/components/ops/identity.rs::create_app_credential_dialog`: `.half()` on
  `Field::date("expiration_date", …)` and on `Field::time("expiration_time", …)`. The dialog
  grid (`style/`, `.wizard-pane`: six columns, `.field.half` spans three, full width under
  520 px) already does the rest, as in *Create Image* and the firewall rule dialog
  (`ops/firewall.rs`).
- `src/components/ops/key_manager.rs` (*Store Secret*): the same two `.half()` calls.
- The help (`K::ExpirationHelp`, `K::SecretExpirationHelp`: "In UTC. A date with no time means
  00:00; …") sits under the time field and would wrap in a half column, making the row uneven.
  Move it to the date field or keep it on the time field, whichever reads better; or give
  `Field` a way to show one help under the pair, if the two sides look unbalanced.
- Check in the browser (dry-run, do not submit) that the date picker's calendar popup and the
  time's hour and minute columns still open in place and are not clipped, in English and
  Spanish (*Fecha de caducidad* / *Hora de caducidad* are longer), light and dark, and at phone
  width.
- Tests: the dialog tests in `identity.rs` and `key_manager.rs` can assert `half` on both
  fields; no request changes (`app_credential_expiry` and `AppCredentialSpec.expires_at` stay).

**Open questions.** None.

## 112. Project › Quotas: who sees *Edit Quotas* (`[ui] quota_edit`)

> ✅ **Done** (2026-11-14). **Built:** `prefs::QuotaEdit { All, Admin, Off }` (default `All`)
> in `Prefs.quota_edit`, read from `[ui] quota_edit` by `server/settings.rs` (any other value
> refused at start-up). `QuotaEdit::allows(is_admin)` decides; `pages/quotas.rs::ServiceCard`
> shows *Edit Quotas* when the card has editable keys and, for the session's project only
> (`QuotaCards own`), `allows(needs::ADMIN.met(&caps()))`. The server: `OsAction::own_quotas`
> (also inside a `Batch`) and `api::quota_edit_gate` in `run_action`: `off` refuses with
> `AppError::invalid` before anything else, `admin` adds `require_admin` (the token's role, also
> in dry-run), `all` leaves it to the policy. Open questions settled as proposed: the setting
> is in `[ui]`, and Identity › Projects › *Quotas* (always admins) and Admin › *Defaults* are
> not affected. Docs: `CONFIGURATION.md`, `moonlight.conf.example`, `SECURITY.md`
> (Authorization), item 82's note. Tests: `quota_edit_is_all_admin_or_off` (settings, bad
> value), `quota_edit_allows_by_setting_and_role`, `own_quotas_are_the_session_projects_only`,
> `quota_edit_gates_the_own_projects_quota_updates` (all three values, a batch, another
> project, a non-quota action).

**Goal.** Project › Quotas (item 82) shows *Edit Quotas* on every card to everyone, and leaves
the decision to each service's policy: on most clouds a member opens the dialog, changes a limit
and only then reads *You have no permission to edit quotas*. Horizon never offers it in the
project dashboard (quotas are edited from Identity › Projects › *Modify Quotas*, by admins).
Let the operator choose with one setting in `moonlight.conf`:

- `all` (the default, today's behaviour): everyone sees the button; the services' policy
  decides.
- `admin`: only tokens with the `admin` role (`needs::ADMIN`) see it.
- `off`: nobody sees it; the page is read-only.

When the button is hidden the cards look the same, without it. The server enforces the same
rule, so a crafted request cannot get past a hidden button.

**Implementation.**

- `src/prefs.rs`: `Prefs.quota_edit: QuotaEdit`, a new enum `QuotaEdit { All, Admin, Off }`
  (`#[serde(rename_all = "lowercase")]`, `#[default] All`), next to `PagedLists`.
  `src/server/settings.rs`: read `[ui] quota_edit` into it (unknown values refused at start-up,
  like the other enums), with a test alongside `admin_section_is_horizons_flavor_edit_…`.
- `src/pages/quotas.rs::ServiceCard`: `editable` becomes `editable && allowed`, where
  `allowed` comes from `prefs_tracked().quota_edit` and, for `Admin`, the session's roles
  (`needs::ADMIN.met(&caps())`, as the Admin nav does). Keep it in a plain function
  (`quota_edit_allowed(QuotaEdit, is_admin) -> bool`) so it is unit-tested.
- Server (`src/api.rs`, the write gate around `require_admin`, line ~561): for an
  `OsAction::QuotaUpdate` on the session's own project (also inside a `Batch`; add an
  `OsAction::own_quotas(session_project)` beside `other_projects_quotas` in
  `model/action.rs`): `Off` refuses it with an `AppError::invalid`, `Admin` calls
  `require_admin`, `All` lets the policy decide as today. Another project's quotas keep
  requiring the role whatever the setting.
- Docs: `CONFIGURATION.md` (the `[ui]` table: key, default `all`, meaning; Horizon column: none,
  Horizon never edits quotas from the project dashboard), `moonlight.conf.example` (`[ui]`,
  commented), and item 82's note.
- Tests: the settings parse (`all`, `admin`, `off`, a bad value), `quota_edit_allowed`'s four
  cases, `own_quotas` (plain, batch, another project), and the gate: a dry-run `QuotaUpdate`
  refused with `off`, and refused for a non-admin with `admin`. Browser in dry-run, do not
  submit: with each value, the Quotas page as a member (no `admin` role) and as an admin.

**Open questions.**

- Does `off` also hide *Edit Quotas* on Identity › Projects › *Modify Quotas* (another project,
  already admins only)? Proposed: no, the setting is about Project › Quotas; an operator who
  wants no quota edits at all uses the services' policy. Admin › *Defaults* (`DefaultQuotaUpdate`)
  is not affected either.
- `[ui]` or a new `[quotas]` section? Proposed `[ui] quota_edit`, as `paged_lists` is there.

## 113. Project › Quotas: readable labels for the firewall quotas

> ✅ **Done** (2026-11-14). The test cloud's Neutron details report `firewall_group`,
> `firewall_policy` and `firewall_rule` (singular, as neutron-fwaas registers them; checked on
> Project › Quotas' *Network* card); `ops::quota_label` maps them to the Firewall panel's
> `K::FirewallGroups`, `K::FirewallPolicies`, `K::FirewallRules`. No other Neutron key was
> shown raw. Labels only, as proposed: they stay read-only rows (not in
> `QuotaService::Network.keys()`, as in Horizon). Test: `quota_labels_cover_per_type_and_unknown_keys`
> gains the three keys in both languages.

**Goal.** With FWaaS v2 on the cloud (item 93), Neutron's quota details also report the firewall
quotas, and Project › Quotas' *Network* card (item 82) shows them under their API names
(`firewall_group`, `firewall_policy`, `firewall_rule`) where every other row reads *Networks*,
*Ports*, *Security Group Rules*. Show *Firewall Groups*, *Firewall Policies* and *Firewall
Rules* (*Grupos de cortafuegos*, *Políticas de cortafuegos*, *Reglas de cortafuegos*), as the
Firewall panel's tabs already say. The same labels appear in Identity › Projects › *Modify
Quotas* (same `QuotaCards`) and in *Edit Quotas* if the keys become editable (below).

**Implementation.**

- `src/components/ops/quotas.rs::quota_label`: add `(Network, "firewall_group") =>
  K::FirewallGroups`, `(Network, "firewall_policy") => K::FirewallPolicies` and
  `(Network, "firewall_rule") => K::FirewallRules`; the three i18n keys exist in both languages
  (`src/i18n.rs`). Confirm the exact key names against the test cloud's
  `GET /v2.0/quotas/{project}/details` first (neutron-fwaas registers them singular; the user
  saw them as "firewall_groups" in the card), and label any other Neutron key the card still
  shows raw while there.
- Editable or not: `QuotaService::Network.keys()` (`src/model/quota.rs`) lists the keys *Edit
  Quotas* offers and `actions::quota_update` accepts; the firewall ones are not in it, so they
  are read-only rows today. Horizon's *Modify Quotas* has no firewall quotas either. Proposed:
  labels only; adding them to `keys()` is a one-line change (plus a dry-run case in
  `quota_updates_send_only_the_changed_keys`) if the user wants them editable.
- Tests: `quota_labels_cover_per_type_and_unknown_keys` gains the three keys in both languages.
  Browser check: Project › Quotas on a project of the test cloud with FWaaS, English and
  Spanish.

**Open questions.** Editable as well as labelled? Proposed: labels only (see above).

## 114. Login page: a background image instead of the two-colour band

> ✅ **Done.** `style/main.css` `.login-page` paints the theme's image (`center / cover
> no-repeat`) instead of the gradient. The user then asked for one
> image per theme: `public/background-light.jpeg` (wooden discs on grey-brown) and
> `public/background-dark.jpeg` (blue glass petals on navy), both 2560×1440. `light-dark()` takes
> only colours, so the light image is `.login-page`'s own background and the dark one a
> `.login-page::before` layer over it (`isolation: isolate`, `z-index: -1`, so it stays behind the
> card). `--login-dark-layer` is that layer's opacity, switched like `color-scheme`: 0 by default, 1
> under `prefers-color-scheme: dark` unless `data-theme="light"`, and always under
> `data-theme="dark"`. The opacity eases over `calc(var(--motion) * 3)`, so a theme switch
> crossfades instead of cutting (about 480 ms; 0 under reduced motion). Both images load whatever
> the theme, which keeps the switch instant. `--login-bg-light` / `--login-bg-dark` (`#4c4242`,
> `#041934`) are each image's own backdrop (sampled from its corner), shown while it loads.
> Checked against the dev server (`moonlight.conf`), signed out in an
> isolated context: both images answer 200 `image/jpeg` (129 252 and 102 099 bytes); the computed
> image and colour are right in all six cases (OS light / dark × no `data-theme` / `light` /
> `dark`); light at 1440×900 and dark at 390×844 keep the subject in view with `center`, the card
> and the white *Theme* / *Language* menus stay readable; no horizontal scroll at 390 px, no console
> errors or warnings. The first image, `public/background.jpeg`, was then deleted (the plan below
> still describes it).
>
> Also asked by the user: switching *Authenticate using* between *Keystone Credentials* and a
> federated choice no longer jumps. `pages/login.rs` no longer sets `display: none` on
> `.login-fields`; it gives it `class:collapsed` and `inert` (out of the tab order and the
> accessibility tree, as before), with a new `.login-fields-inner` inside. In `main.css` the
> wrapper is a one-row grid whose row eases from `1fr` to `0fr` (with opacity, `var(--motion)`, so
> `prefers-reduced-motion` turns it off); a `-14px` bottom margin takes back the form's gap. Works
> in every current browser, unlike transitions to `height: auto`. Measured frame by frame: the card
> goes 323 → 481 px and back in about 160 ms, ending exactly at the old heights; the button
> switches between `<a>` and `<button>` as before; the focus ring is not clipped; no console
> messages.
>
> Theme crossfade checked through the real *Theme* menu: the layer's opacity goes 0 → 1 and back in
> about 480 ms; the card stays on top; *Automatic* with the OS in dark gives 1; with
> `prefers-reduced-motion: reduce` the duration is `0s`; no console messages. The two new
> images still have to be added to git with the commit.

**Goal.** The login page (`pages/login.rs`, `.login-page`) paints a flat band: `--utility`
(`#2b3447`) over the top 38 % of the viewport, `--bg-soft` below. Show the image the user added
instead, `public/background.jpeg` (2560×1440, 75 KB, dark navy with blue and teal rings in the
lower half), covering the whole page behind the card, in light and dark theme alike. The card,
the *Theme* / *Language* menus at the top right (white text, `.login-top`) and the login
message stay as they are and stay readable. Horizon shows a plain login page (themes can set
an image through `login.html`); nothing to copy from it.

**Implementation.**

- `public/` is Leptos' `assets-dir` (`Cargo.toml`), copied to `target/site/` and served from
  `/` by `leptos_axum::file_and_error_handler` (as `/favicon.svg`), and the `Dockerfile` ships
  `target/site`: the image is reachable as `/background.jpeg` with no code change. It is
  untracked today (`git add public/background.jpeg` with the item).
- `style/main.css` `.login-page`: replace the `linear-gradient(…)` with
  `background: var(--utility) url("/background.jpeg") center / cover no-repeat;` (the colour
  shows while it loads or if it is missing). Keep `min-height: 100vh`. Check at phone width
  that `cover` keeps the rings in view (`center bottom` if they crop away) and that the card's
  shadow (`--shadow-strong`) still separates it on the dark image; the white `.login-top`
  summaries now sit on navy, which suits them better than before.
- No hex colour in the rule (AGENTS.md §7): the fallback is the `--utility` token.
- Tests: none in Rust (CSS only). Browser check: `/login` signed out, light and dark theme,
  desktop and a 390 px wide viewport; `GET /background.jpeg` answers 200 `image/jpeg`; no
  console errors. The browser may keep the old `moonlight.css` (AGENTS.md §6: swap the `href`).

**Decided** (2026-11-14, the user): the image is fixed (no setting; `[login] background_url` is
a follow-up if another deployment asks), and it may be committed to the public repository.

## 115. Admin › Networks: the network type in the list and the detail page

> ✅ **Done** (2026-11-14). Admin › Network › Networks has a *Network Type* column after
> *Name* (`K::NetworkType`, "Network Type" / "Tipo de red"; `pages::admin::network_type`, `-`
> without provider attributes), sorted on the page: the header has no `pager::server_key`, so
> the paged list never asks Neutron to sort by it. `admin_network_search` includes the type, so
> typing `vlan` filters the page. The filter bar has a *Network Type* filter
> (`type` → `provider:network_type`, a choice of `vlan`, `vxlan`, `geneve`, `flat`, `gre`,
> `local`; `model::NETWORK_FILTERS`, label in `pager::filter_bar`), so Neutron filters every
> page; it is in `ADMIN_ONLY_FILTERS`, so a Project panel neither offers nor accepts it. The
> network detail's *Information* card shows *Network Type*, *Physical Network* and
> *Segmentation ID* after *External* only when `row.provider` is `Some`
> (`pages::details::network_overview`): members see nothing new. No new API calls.
> Tests: `network_type_is_a_column_and_searchable` (column order, no server key, search),
> `network_detail_carries_the_provider_attributes` (`vxlan`, null physical network),
> `multi_segment_networks_have_no_single_provider`,
> `the_network_type_filter_offers_every_provider_type` and the `paging` case for `type`.
> Both clippy variants clean, rustdoc (ssr) clean, 613/613 tests. Not checked in the browser
> (the DevTools tunnel was down).
> Still open: multi-segment networks (`segments` list) show `-`; showing their types joined
> waits for a cloud that has one.

**Goal.** Admin › Network › Networks shows each network's type (`provider:network_type`:
`flat`, `vlan`, `vxlan`, `geneve`, `gre`, `local`) as a *Network Type* column, sortable, and
the network detail page shows the type, physical network and segmentation ID in its
*Information* card. Horizon shows *Provider Network* (type, physical network, segmentation ID)
in the admin network detail only, not in the list; the list column is ours.

**Implementation.** No extra API calls: Neutron already returns `provider:*` to admins in
`GET /v2.0/networks` and `GET /v2.0/networks/{id}`, and `mapping::provider_network` already
reads them into `NetworkRow::provider` (`Option<ProviderNetwork>`, `None` for members), for
both `fetch::admin_networks` / `admin_networks_page` (no `fields=` filter, so the attributes
come with the page) and `fetch::network_detail` (`mapping::network_detail` builds `row` from
the same mapper). Today the value is used only by *Edit Network*'s read-only intro
(`i18n::provider_summary`).

- List: a column in `pages::admin::admin_network_columns`, after *Name*: `K::NetworkType`
  (new key, "Network Type" / "Tipo de red"), value `n.provider.map(|p| p.network_type)` via
  `dash`, `.sort_text(…)`. Client sort only; check whether the paged list's server sort
  (`paging.rs`) needs the key excluded, as Neutron does not sort on `provider:network_type`.
  Add it to `admin_network_search` too, so typing `vlan` filters.
- Detail: in `pages::details::network_overview`, only when `d.row.provider` is `Some` (members
  see nothing new): *Network Type*, *Physical Network* (`K::PhysicalNetwork` exists) and
  *Segmentation ID* (`K::SegmentationId` exists), each `dash` when absent (`vxlan` has no
  physical network, `flat` no segmentation ID).
- Open question: multi-segment networks (`segments` extension, ML2 with several segments)
  return a `segments` list instead of `provider:*`, so `provider_network` gives `None`. Showing
  `segments[*].provider:network_type` joined (`vlan, vxlan`) would cover them; decide once a
  cloud has one. A mapping test with a `segments` body either way.
- Tests: the mapping already has `provider_attributes_are_read_when_admins_get_them`; add one
  that the detail row carries `provider`. No writes.

## 116. QoS Policy selects: the ID after a duplicated policy name

> ✅ **Done** (2026-11-14). `model::Choice` has `hint: Option<String>` (`#[serde(default)]`,
> `None` from `Choice::new`), shown after the label but not part of it.
> `mapping::network::qos_policy_choices` sets it to the policy ID only on names that occur more
> than once (an unnamed policy, whose label is already its ID, gets none).
> `components::select::Combo` prints it as `<span class="combo-hint mono">` in each option and
> in the closed combo's label (`.combo-hint`: `--ink-3`, weight 400, 6px gap);
> `filter_choices` also matches the hint, so typing part of an ID finds the option. Tests:
> `qos_policies_hint_the_id_only_on_duplicated_names` (two `gold`, one `silver`, one unnamed)
> and `filter_finds_an_option_by_its_hint`. Browser (dry-run): *Allocate IP To Project* lists
> the test cloud's four policies (unique names) without hints, as before. The duplicated case
> was not seen in the browser (it would need a second policy of the same name, a write); the
> unit tests cover it.

**Goal.** The *QoS Policy* select (*Allocate IP To Project* and *Create Router*'s gateway
policy) labels each policy by its name. Two policies with the same name (the project's own
and one shared from another project, say) look identical, so the user can't tell which one
they pick. It should not happen, but when it does, each of those options shows the policy's
ID after the name, greyed and in the ID (monospace) style; unique names show the name alone,
as now. The closed select shows the same for the picked one. Horizon shows the bare name.

**Decided** (2026-11-14, the user): only when a name is duplicated; no other change to the QoS
fields (no default policy setting, no field in *Set Gateway* or *Associate Floating IP*).

**Implementation.**

- `model::Choice` gains `hint: Option<String>` (`#[serde(default)]`, `None` from
  `Choice::new`): a secondary text shown after the label, not part of it, so code that
  matches or sorts by `label` is unaffected.
- `server::mapping::network::qos_policy_choices` sets `hint` to the policy ID on the choices
  whose `name_or_id` label occurs more than once in the list (counted after the own/shared
  merge in `fetch::qos_policies_raw`). A policy without a name already shows its ID as its
  label and gets no hint.
- `components::select::Combo` renders the hint after the label in each option (the `<li>`
  that prints `{c.label}`) and in the closed combo's `combo-label`, as
  `<span class="combo-hint mono">`. CSS: a `--muted`-style colour token on `:root` with
  `light-dark(…)`, no hex in the rule; small gap from the name. `filter_choices` matches the
  hint too, so typing part of an ID finds it.
- Tests: `qos_policy_choices` hints only the duplicated names (two `"gold"`, one `"silver"`,
  one unnamed); `filter_choices` finds an option by its hint. No writes, no new API calls.
- Browser (dry-run): open both dialogs and check that unique names look as before. A
  duplicated name needs two policies of the same name; creating one is a write, so only on a
  test cloud the user designates; otherwise the unit tests cover it, and say so.

## 117. Dialogs: animate the size change of a wizard

> ✅ **Done** (2026-11-14), option 2. `components/resize.rs::ease_height(NodeRef<Div>)`, called
> by `DialogView` on the `.modal` box: a `ResizeObserver` (hydrate only; `web-sys` features
> `ResizeObserver`, `TransitionEvent`) sees the new `offsetHeight` after layout and before
> paint, pins the old height with `overflow: hidden`, flushes, sets the new one, and ignores
> its own frames until `transitionend` / `transitioncancel` on `height` (the box's own, not a
> bubbled one) clears the inline style; a change made meanwhile is eased after that. It
> skips when the computed `transition-duration` is zero (`has_duration`, unit-tested), which
> is reduced motion. The observer is disconnected in `on_cleanup` and its closures live in a
> local `StoredValue`, so a dialog closed mid-animation leaves nothing behind. CSS (*Motion*
> section): `.modal { transition: height var(--motion) var(--ease), max-width … }`; the width
> change of the result (at least medium) eases with `max-width`. Browser (dry-run, *Create
> Network*): *Next* eases 512 → 583 px in about 150 ms and *Back* 583 → 512 px, the inline
> height cleared afterwards; under emulated reduced motion `transition-duration` is
> `0s, 0s` and the step change is instant. Not checked: a combo popup open while the box
> resizes keeps its first position (it is placed on open), and Firefox and Safari were not
> tried (the observer is standard there).

**Goal.** A wizard dialog (*Launch Instance*, *Create Network*, *Create Volume*…) jumps to its
new size whenever its content changes: going to another step (the panes have different
heights), a field that appears or disappears (`.when`, `show_if`), a choice list that loads,
and the result, which opens at least `DialogSize::Medium` (wider). The change should ease over
about the dialog motion of item 98 (`--motion`, 160ms, `--ease`) instead, height and width, so
the eye follows it. Under `prefers-reduced-motion: reduce` it stays instant (the tokens are
already `0ms` there). Simple forms and confirmations get it too if it comes for free.

**Implementation.**

- The box is the `.modal` `<div>` in `components/dialog.rs` (the `DialogSize::class()` one,
  around the `modal-backdrop`); the step's fields are in `.wizard-pane` (`form.modal-body`
  scrolls them, the footer stays). `max-height` is capped to the window, so the animation must
  stop at the cap.
- Height is `auto`, and CSS cannot transition `auto` except with
  `interpolate-size: allow-keywords` (Chromium 129+ only: Firefox and Safari would just jump).
  Two options (option 2 chosen, see *Decided* below):
  1. CSS only: `:root { interpolate-size: allow-keywords; }` and a `height`/`width`
     transition on `.modal` (`style/main.css`, *Motion* section). Trivial; only Chromium
     animates, the others behave as today.
  2. Everywhere: a `ResizeObserver` (`web-sys` feature `ResizeObserver`, hydrate only) on the
     dialog's content that, on a change, sets the old height explicitly, then the new one on
     the next frame (`request_animation_frame`), with `transition: height var(--motion)
     var(--ease)` and `overflow: hidden` during it, and clears the explicit height on
     `transitionend`. Mind AGENTS.md §6: the observer's callback must use `try_*` on signals
     (the dialog may close mid-animation) and be disconnected on cleanup.
- Width: `DialogSize` changes `max-width` (Small → Medium on the result); a `max-width`
  transition on `.modal` covers it with either option.
- Check that nothing else breaks: focus stays in the dialog, the combo popups
  (`position: fixed` from the trigger's rect) don't open at a stale position mid-animation,
  and `form.modal-body`'s scroll still works when the content exceeds the cap.
- Tests: CSS and DOM behaviour, so no unit test beyond a pure helper if option 2 has one.
  Browser (dry-run, open dialogs only): *Launch Instance* across steps, *Create Network*'s
  subnet step, a field shown by a checkbox; computed `transition` on `.modal`; no animation
  under emulated reduced motion.

**Decided** (2026-11-14, the user): option 2, the `ResizeObserver` in Rust, so every browser
animates.

## 118. Launch Instance: the flavor's root disk raises the volume size

> ✅ **Done.** `components/ops/instances.rs::raise_volume_size` raises *Volume Size (GB)* to
> `max(image minimum, flavor root disk)`, never lowering it; the flavor counts only with *Create
> New Volume* Yes and a root disk above 0. The `.on_change` hook runs it on `source_id`,
> `flavor` and `create_volume`, so going back to Source or turning the volume on later also
> raises it. `.check` is unchanged: only the image minimum is an error, a smaller size typed by
> hand is accepted (no warning). Test:
> `allocating_a_flavor_raises_the_volume_size_to_its_root_disk` (20 → 50, keeps 100, keeps 50
> after a smaller flavor, disk 0 ignored, a later image keeps the flavor's 50, No leaves the size
> until the volume is turned on). 620 tests pass, both clippy runs clean. Not checked in the
> browser yet (the DevTools tunnel was down): Source → 20 GB → a bigger flavor → back to Source,
> and the preview's `block_device_mapping_v2` `volume_size`.

**Goal.** In *Launch Instance*, when *Create New Volume* is Yes, the *Volume Size (GB)* typed on
the Source step must be at least the root disk of the flavor picked on the Flavor step. Allocating
a flavor whose root disk is bigger than the volume overwrites the size with it; a bigger volume is
kept. E.g. a volume set to 20 GB becomes 50 GB when a flavor with a 50 GB root disk is allocated;
one set to 100 GB stays at 100 GB. Same rule as the image's minimum (item 2): raised, never
lowered, so switching back to a smaller flavor keeps the larger size. A flavor with root disk 0
("image size") changes nothing. As far as known Horizon's size follows only the image (not checked
against Horizon yet); this keeps the boot volume from being smaller than the flavor advertises.

**Implementation.**

- `components/ops/instances.rs::launch_with`, the `.on_change` hook: add a `"flavor"` arm next
  to `"source_id"`. When `creates_volume(v)` and the chosen flavor
  (`chosen(sets, Some(ChoiceSet::Flavors), v.get("flavor"))`) has `facts.disk_gb > 0`, set
  `volume_size` to `max(current, disk_gb)`, parsed the way the `"source_id"` arm does. Factor
  the "raise `volume_size` to at least N" step into a small helper shared by both arms.
- The `"source_id"` arm should take the flavor into account too, so allocating an image after the
  flavor (going back to Source) does not drop below the flavor's disk:
  `max(current, min_volume_gb(image), flavor disk)`.
- The flavor hook only fires on a flavor change. Turning *Create New Volume* on after picking the
  flavor would not raise the size: decide whether `"create_volume"` also runs the raise (likely
  yes, cheap).
- `.check`: keep the image minimum as the only error; do not reject a size below the flavor's disk
  typed by hand afterwards (the user may want a smaller volume). Open question for the user if
  that should warn instead.
- `model/choice.rs`: nothing new; `Facts::disk_gb` is already mapped for flavors
  (`server/mapping/choices.rs`).
- Tests next to `allocating_an_image_raises_the_volume_size_like_horizon`: a flavor raises
  20 → 50, keeps 100, keeps the value when a smaller flavor follows, ignores disk 0 and does
  nothing with *Create New Volume* No. The `sets()` fixture already has flavors with `disk_gb`.
- Browser (dry-run, do not submit): Source → volume 20 GB → Flavor with a bigger root disk →
  back to Source shows the new size; the preview's `block_device_mapping_v2` `volume_size` matches.

## 119. Admin › Volume › Storage Pools: backend capacity and usage

> ✅ **Done.** `/admin/storage_pools` (`pages/storage_pools.rs`, `StoragePoolsPage`) after
> *Volume Types* in `K::VolumeAdminGroup`, gated like the group (admin, `block-storage`); the server
> functions `get_admin_storage_pools` / `get_admin_storage_pool` call `require_admin`. Fetcher
> `fetch::admin_storage_pools`: `get_pools?detail=true`, `volumes/detail?all_tenants` and
> `snapshots?all_tenants` in parallel (3 calls, 2.2 s on the test cloud). Model `StoragePools` /
> `StoragePoolRow` / `Capacity` (`Gb`, `Infinite`, `Unknown`) in `model/admin.rs`; mapper
> `mapping::storage_pools` and `pool_counts` in `server/mapping/volume.rs` (`CANONICAL_POOL_KEYS`;
> the rest becomes `extra`). Volume count by `os-vol-host-attr:host`; a host without `#pool` goes to
> its backend's only pool, else is not counted. The *Volumes* count links to Admin › Volumes
> filtered by host (`?f=host&q=…`). Detail page `/admin/storage_pools/:name` (`path_segment`
> percent-encodes `@` and `#`; the server filters the list, no per-pool GET exists): *Information*
> and *Capacity* cards, then *Vendor Capabilities* (raw keys, hidden when empty). On the test cloud
> (three NetApp FC pools) the counts match Cinder's: 77 volumes on the first pool, the same as
> Admin › Volumes filtered by its host; the detail URL round-trips, and NetApp's 24 extra keys show.
> NetApp does not report `provisioned_capacity_gb`, so the *Provisioned* donut is shown only when
> some pool reports it (`StoragePools::reports_provisioned`); the column shows `-`. Tests: capacity
> parsing (numbers, strings, `infinite`, `Unknown`, `<is> True`, no `capabilities`, NetApp-shaped
> split), per-pool counts, totals, URL encoding and capacity text/sort. Not compared with
> `openstack volume backend pool list --long` (no CLI here). Left for later: Admin › Snapshots has
> no host filter, so the snapshot count is not a link.

**Goal.** Admins see how full each block-storage backend is, the way Admin › Hypervisors shows
compute. A new panel under Admin › Volume (next to *Volume Types*) lists every Cinder pool
(`host@backend#pool`) with: backend name, storage protocol, vendor and driver version; total,
free, allocated and provisioned capacity (GB); reserved percentage and over-subscription ratio;
thin / thick provisioning; and the number of volumes (and snapshots) on it. Above the table, a
*Storage Summary* of donuts like *Hypervisor Summary*: used of total across all pools. Horizon has
no such view (System Information › Block Storage Services lists only the `cinder-volume`
services, without capacity), so this goes beyond parity; the CLI equivalent is
`openstack volume backend pool list --long`. Read-only. Named *Storage Pools*, Cinder's term,
as a panel of its own (decided by the user, 2026-11-14). Whatever extra a driver reports beyond
the canonical capabilities (NetApp reports many) is shown too, on the pool's detail page.

**Implementation.**

- Data: Cinder `GET scheduler-stats/get_pools?detail=true` (admin policy
  `scheduler_extension:scheduler_stats:get_pools`), SDK
  `block_storage::v3::scheduler_stat::pool::list` with `.detail(true)`. It is already called
  without detail for *Migrate Volume*'s destinations (`fetch.rs`, `ChoiceSet::CinderPools`,
  `mapping::network::pool_choices`). Each pool has `name` and `capabilities`:
  `total_capacity_gb`, `free_capacity_gb`, `allocated_capacity_gb`, `provisioned_capacity_gb`,
  `reserved_percentage`, `max_over_subscription_ratio`, `thin_provisioning_support`,
  `thick_provisioning_support`, `volume_backend_name`, `storage_protocol`, `vendor_name`,
  `driver_version`, `multiattach`, `timestamp`, and for some drivers `total_volumes`. Capacities
  may be numbers, numeric strings, or `"infinite"` / `"unknown"` (shown as such, left out of
  the summary); keep the pure parser in `server/mapping` with tests on those cases.
- Volume count: `total_volumes` is not reported by every driver (e.g. RBD). Count volumes per
  pool from `os-vol-host-attr:host` of every project's volumes (`fetch::admin_volumes`, already
  used by Admin › Volumes), and snapshots through their volume. When the driver reports
  `total_volumes` too, it is shown as a vendor capability (below); the column is our count.
- **Vendor capabilities** (the user, 2026-11-14): drivers report more than the canonical keys
  (NetApp: `netapp_dedup`, `netapp_compression`, `netapp_raid_type`, `netapp_disk_type`,
  `netapp_thin_provisioned`, `netapp_aggregate`, `utilization`, `dedupe`, `compression`…; Pure,
  PowerMax, Ceph have their own; key names from memory, check them on a real pool). Every key of
  `capabilities` that is not one of the canonical ones above is kept as an `(key, value)` list,
  sorted by key, values rendered as text (nested objects or lists as compact JSON). Shown on a pool
  detail page `/admin/storage_pools/:name` (the row's pool name links to it; the name has `@` and
  `#`, so URL-encode it): the canonical fields as `Kv` rows (like `MetadefDetailPage`), then a
  *Vendor Capabilities* table with *Key* / *Value*, hidden when empty. Keys stay raw, not translated
  (vendor-defined). The mapping test includes a NetApp-shaped pool to assert the split between
  canonical and vendor keys.
- Model: a `StoragePools { pools: Vec<StoragePoolRow> }` in `model/admin.rs`, next to
  `Hypervisors` / `HypervisorRow`, with a `totals()` like `Hypervisors::totals` for the donuts.
- Fetcher `fetch::admin_storage_pools` (two GETs in parallel: pools and volumes), a server fn
  `get_admin_storage_pools`, page `StoragePoolsPage` in `pages/admin.rs` modelled on
  `HypervisorsPage` (summary `Donut`s, then `DataTable`, search by pool name and backend), route
  `/admin/storage_pools` in `app.rs`, nav entry in the `K::VolumeAdminGroup` group of
  `components/nav.rs`, gated on `needs::ADMIN` and the volume service. A click on the volume
  count could open Admin › Volumes filtered by host (if that filter exists; else later).
- i18n both languages: panel title, columns, summary labels (*Capacity Usage*,
  *Provisioned*…).
- Tests: the mapping (numbers, strings, `infinite`, missing `capabilities`), the per-pool volume
  count, and the totals. Browser on the dev server: the panel against the test cloud's pools,
  numbers compared with `openstack volume backend pool list --long`.

## 120. Load testing: a fake OpenStack, user scenarios, and mapper benchmarks

> 🚧 **In progress** (2026-11-15). Slices (a), (b) and (c) are built and measured; left: (d), a
> short run against the test cloud, waiting for the test users the user will create (see the end of
> this note). Three
> findings below are for separate fixes.
>
> **What exists.** `loadtest/`, a crate of its own (own `Cargo.toml` and `target/`, git-ignored;
> not part of Moonlight's build), with the commands in `loadtest/README.md`; AGENTS.md §2 points
> at it. `fake-openstack` (axum, one port, a prefix per service: `/identity`, `/compute`,
> `/network`, `/volume`, `/image`) does Keystone discovery, `POST auth/tokens` (any password;
> rescoping; a distinct token per sign-in; a catalog pointing back at it), `auth/projects`, and the
> GETs of the journey's pages and of the layout's capabilities, plus tenant usage and Neutron quota
> details. Payloads are generated (`--servers`, `--volumes`, `--images`, `--flavors`,
> `--networks`), marker pagination and `next` links work, `--delay-ms` / `--jitter-ms` slow it
> down. Writes answer `405`, unknown paths `404` (printed), and Ctrl-C prints the requests
> answered per endpoint. `scenarios` (Goose 0.19) has two scenarios. `instancesuser` loads
> Instances (full load 1 : in-app navigation 3). `projectuser` is a working session: Overview
> (`overview`, `get_usage`), Instances ×2, an instance's detail ×2 (IDs from its own
> `list_instances` answer, so it runs on a real cloud too), Volumes, Networks, plus one full load
> per round of one of those pages, in turn. Each user signs in once (`GET /login`, then the login
> server function with `sec-fetch-site: same-origin`, which `same_origin_only` requires).
> Accounts come from `LOADTEST_USERS` (taken in turn) or `loaduser<N>`, the password from
> `LOADTEST_PASSWORD`, think time from `LOADTEST_WAIT_MS`. `loadtest/moonlight.loadtest.conf`
> points at the stub, sets `default_region` (see the findings), `[login] max_failures = 0` and
> `secure_cookies = false`. Unit tests: 3 in the stub, 3 in the scenarios. `benches/mapping.rs`
> (`criterion` 0.8 as a dev-dependency, without plotters and rayon; `required-features = ["ssr"]`)
> times `mapping::instances` (and its JSON), `volumes`, `networks` and `images` on 100 / 1,000 /
> 5,000 rows. `server::mapping` was already public under `ssr`, so the item's open question needed
> no re-export. Run it with `CARGO_TARGET_DIR=target/bench`: a bench also builds the `moonlight`
> binary in the `release` profile, and in `target/` it replaced the one `cargo leptos build
> --release` made (that binary then warns that `LEPTOS_OUTPUT_NAME` is not set).
>
> Server-function URLs end in a hash of the checkout path and module (`server_fn`'s default), the
> same for every function in `api.rs`, so they differ between checkouts: the scenario reads it from
> the login form's `action`.
>
> **Baselines** (2026-11-15, 0.4.3 release build with `--precompress`, porygon: 16 vCPU, 31 GiB;
> Goose, Moonlight and the stub on the same machine; 50 servers, 50 volumes, 20 images, 10
> flavors, 5 networks; `default_region` set; fresh processes; think time 1–3 s unless "none"):
>
> | Run | Users | Req/s | Fails | p99, in-app navigations | p99, full loads | CPU | Peak RSS |
> | --- | ----- | ----- | ----- | ----------------------- | --------------- | --- | -------- |
> | `instancesuser`, warm, 2 min | 200 | 100 | 0 | 5.0 ms | 15 ms | ≈ 0.5 core | 416 MB |
> | `instancesuser`, no think, 1 min | 32 | 2,227 | 0 | 20 ms | 41 ms | ≈ 10 cores | 438 MB |
> | `projectuser`, warm, 2 min | 200 | 112 | 0 | 2.5–5.6 ms | 6.8–16 ms | ≈ 0.25 core | 442 MB |
> | `projectuser`, warm, 1 min | 50 | 28 | 0 | — | — | < 0.1 core | 180 MB |
> | `projectuser`, cold cache, 2 min | 200 | 112 | 1 ¹ | 2.2–5.8 ms | 8.9–16 ms | ≈ 0.4 core | 409 MB |
> | `projectuser`, slow cloud ², 2 min | 200 | 103 | 0 | 202–204 ms | 206–391 ms | ≈ 0.25 core | 507 MB |
> | `projectuser`, no think, 1 min | 32 | 4,073 | 0 | 11–14 ms | 21–35 ms | ≈ 8 cores | 194 MB |
>
> ¹ A client-side `SendRequest` error with nothing in Moonlight's log, likely a request cut when
> the run stopped. ² `--delay-ms 100 --jitter-ms 100` on every OpenStack call. The cold runs
> (`lookup_seconds = 0`) and the first `instancesuser` runs had `default_region` unset.
>
> What the runs say. The journey cost the stub 60,800 OpenStack calls for 13,400 Moonlight requests
> (about 4.5 per request) warm, and 95,100 cold (53 % more; flavors, images and volumes are then
> fetched on every page), for 0.5–2.5 ms more latency. On the slow cloud every in-app navigation
> took about one OpenStack call (≈ 200 ms), so the parallel fetches work. A sign-in took ≈ 1 s
> (about five sequential round trips), and a full Instances load 214–391 ms (sometimes two
> sequential round trips; not investigated). Mapping costs 1.8–3.3 µs per server: 5,000 instances
> take 16.7 ms to map and 2.6 ms to serialise; 5,000 volumes 4.8 ms, networks 3.7 ms, images
> 5.3 ms.
>
> **Findings, for separate items:**
>
> 1. **With `[keystone] default_region` unset, each sign-in builds its scoped connection twice.**
>    `os::new_session` scopes with no region (cached under that key), then stores the catalog's
>    first region in the session, so the first page misses the cache and rescopes and discovers
>    again: 3 tokens and 2 discoveries per sign-in instead of 2 and 1, the first Overview took
>    413 ms instead of 102 ms on a 100 ms cloud, and the extra connection held about 90 MB per 200
>    users. Fix: in `new_session`, cache the connection under the chosen region's key too when it
>    serves that region (a single-region catalog), or build the region's connection right away.
> 2. **Memory grows by about 1.7 MB per signed-in session** (180 MB with 50 users, 442 MB with
>    200, `default_region` set), so 1,000 sessions on a replica would need ≈ 1.9 GB. Likely the
>    per-token caches in `server/config.rs`, mainly `connections` (one `AsyncOpenStack` per token,
>    project and region, each with its own HTTP client and TLS setup; 15 min idle, 2,000 max), plus
>    lookups. Check with a heap profile, or by sharing one `reqwest::Client`.
> 3. **The login page's `<Title>` panics under concurrent loads** (`pages/login.rs`,
>    `text=move || i18n.t(K::LoginTitle)`): `leptos_meta::TitleContext::as_string` runs the closure
>    from `leptos_axum::handle_response_inner` after the render's owner is gone ("Tried to access a
>    reactive value that has already been disposed"), or outside the request's arena ("the
>    `sandboxed-arenas` feature is active, but no Arena is active", also once on the first request
>    after a start). 32 panics for 32 concurrent sign-ins, 61 in 400 `/login` loads under load. No
>    broken response was seen (all 400 pages complete, with their `<title>`), but each costs an
>    unwind and a log entry. Every other page passes `<Title>` a plain string; the closure is what
>    retitles the tab when the language changes on the login page. Fix: a plain string on the
>    server (`#[cfg(feature = "ssr")]`), the closure only in the browser.
>
> Summarised for users in README.md, *Performance* (2026-11-15).
>
> **Left: (d), the test cloud. Kept open until the user creates test users for it** (user's
> decision, 2026-11-15). The release build serves `moonlight.conf` on `127.0.0.1:3100`
> (`RUST_LOG=moonlight=debug` so the log counts each server function's calls), and the user runs
> `scenarios --scenarios projectuser` against it from their own shell with 5 users for 2 minutes,
> the password typed into `read -rs` (never in a file or handled by the agent; README, *Against
> a real cloud*). Then record latency, OpenStack calls per page and any errors here.

**Goal.** Know how much load one Moonlight replica takes and catch performance regressions,
emulating real users rather than hammering one URL. Moonlight calls OpenStack with each user's
own token on every page, so load against a real cloud mostly measures Keystone, Nova and
Neutron. The work therefore has three levels, each answering a different question:

1. **Moonlight alone** (the main one): Moonlight in front of a fake OpenStack that answers
   instantly (or with a set delay), loaded with scripted users. Measures Moonlight's own
   throughput, p50 / p95 / p99 latency, CPU and memory (SSR, server functions, mapping, caches,
   cookie decryption).
2. **Real journeys on the test cloud**: the same scenarios against ttcp-dev at low concurrency
   (5–20 users), GETs only, never writes. Measures what a user feels and how many OpenStack
   calls Moonlight sends per page.
3. **Micro-benchmarks**: `criterion` on the pure mappers with large inputs (1000 servers…),
   cheap enough for CI and to compare before / after a change.

Horizon has no equivalent; this is tooling, not a panel.

**Implementation.**

- Tool: [Goose](https://book.goose.rs) (Rust load tester: scenarios as code, ramp-up, per-request
  p50 / p95 / p99, HTML report), chosen over k6 (JavaScript) so the scenarios live in the repo
  in the same language. A separate crate `loadtest/` with its own `Cargo.toml` (Moonlight is a
  single crate, not a workspace; keep the load tester and its dependencies out of the server and
  WASM builds). Two binaries: `fake-openstack` and `scenarios`.
- **Fake OpenStack** (`loadtest/src/bin/fake_openstack.rs`, axum): enough of the APIs for the
  scenarios to run. Keystone: version discovery at `/` and `/v3`, `POST /v3/auth/tokens`
  (password; returns `X-Subject-Token` and a catalog whose endpoints all point back at the stub),
  `GET /v3/auth/projects`, `GET /v3/users/{id}/projects`, rescoping. Then the GETs that
  `fetch::instances` sends (servers detail, flavors, images, volumes, all in parallel through
  `tokio::join!`), plus volumes, networks, ports, floating IPs and the Overview's limits / quotas.
  Payload sizes are configurable (N servers, N volumes…), built from the shapes of
  `server/mapping/fixtures.rs` (move or copy the generators; `fixtures` is `pub(super)` and
  test-only). Options: `--delay-ms` per call, plus a jitter, to emulate a slow cloud and exercise
  the parallel fetches and `os::REQUEST_TIMEOUT` (20 s). Writes answer 405: the scenarios are
  read-only. A `moonlight.loadtest.conf` points `[keystone] url` at the stub; use it only for
  this, never instead of `moonlight.conf` for the dev server.
- **Scenarios** (`loadtest/src/bin/scenarios.rs`): each Goose user signs in **once** (the login
  form POST, which keeps the `ml_session` cookie) and then loops a weighted journey with think
  times, for example Overview → Instances → an instance's detail → Volumes → Networks → idle 5–30 s.
  Each step sends both the SSR page `GET /project/…` and the server-function calls the hydrated
  page makes (`POST /api/list_instances…`, `api.rs`; record the exact names and bodies from the
  browser's network tab), so it matches what a browser really sends. Signing in on every request
  would mostly measure Keystone token issuance and trip `[login] max_failures` (per process,
  `server/throttle.rs`).
- Cache realism: the moka connection and lookup caches are keyed by a hash of token, project and
  region (`server/os.rs`, `[cache] lookup_seconds`). With one shared user, every request hits a
  warm cache. The stub hands each sign-in a distinct token, and scenarios use N distinct usernames
  (the stub accepts any password). Run both warm (`lookup_seconds = 30`) and cold
  (`lookup_seconds = 0`).
- What to run against: a release build only (`cargo leptos build --release --precompress`,
  `./target/release/moonlight --config-file moonlight.loadtest.conf`). The dev server's debug build
  and its 44 MB WASM say nothing about production; never build release while `watch` is serving
  (AGENTS.md §6). Load generator, Moonlight and the stub on one machine is fine for comparing two
  versions; for absolute numbers, put the load generator on another host. Behind a proxy that
  sets `[log] client_ip_header`, every Goose user is the same address to the throttle.
- Level 2 against ttcp-dev: the same `scenarios` binary pointed at the dev server's or a release
  replica's URL, with real test accounts from environment variables (never committed), low user
  counts and a short duration, GETs only. Read the OpenStack calls per page from the
  `3 API · 0.41 s` chip counters in Moonlight's log, next to Goose's latency.
- Level 3: `benches/mapping.rs` with `criterion` (`[[bench]]`, `required-features = ["ssr"]`) on
  `mapping::instances`, `mapping::volumes` and similar with 100 / 1000 / 5000 rows. Open question:
  `server::mapping` must be reachable from a bench (an external crate), so either a `pub` path
  behind `ssr` or a `#[doc(hidden)] pub mod bench_api` re-export; decide when doing it.
- Output: a `doc/loadtest.md` (or a section in README) with the commands, and the first baseline
  recorded in this item's progress note (machine, users, RPS, p50 / p95 / p99, RSS), so later
  runs can be compared.
- Open questions: whether to add a CI job (only level 3 is cheap and stable enough to run there);
  whether Moonlight should expose a `/metrics` endpoint (Prometheus) for server-side numbers
  during a run, or whether `ps` / `top` plus the log are enough.
- Slices, in order: (a) fake OpenStack plus a sign-in → Instances scenario, first baseline;
  (b) the full weighted journey, warm and cold cache, slow-cloud delay; (c) `criterion` benches;
  (d) level 2 on ttcp-dev and the doc.

## 121. *Your session has expired* dialog: only *Sign In*

> ✅ **Done** (2026-11-15). The dialog's `Phase::Expired` footer (`components/dialog.rs`) has
> only *Sign In* (`<a href="/login" rel="external">`, a full load). `close()` checks the phase: in
> `Phase::Expired` the `×`, Escape and a backdrop click call `layout::hard_reload(Some("/login"))`,
> so every way out signs in again; other phases close the dialog as before. `Phase::Failed` keeps
> *Back* and *Close*. The error page (`ErrorPage`, `components/widgets.rs`) no longer shows *Back to
> safety* next to *Sign In* for `Unauthenticated` (it led to `/login` too; *Retry* and the region
> switch were already hidden there). The jobs tray's `JobState::Expired` card already had only
> *Sign In* (plus the card's own dismiss, which removes the card and is not a dead end): unchanged.
> No new i18n keys. Clippy clean (ssr and hydrate), 625 tests pass. Not checked in the browser:
> an expired session needs the token to run out (about 1 h) or a short-lived scratch config,
> which the user hasn't asked for.

**Goal.** When a dialog's action finds the session expired (roadmap 76), the dialog shows *Your
session has expired* with two buttons, *Close* and *Sign In*, and both end on the login page:
the session is gone, so wherever *Close* leaves the user, the next request sends them to
`/login`. Two buttons suggest a choice that does not exist. For an expired session the only way
forward is signing in again, so the dialog should offer exactly that: one primary *Sign In*
button. Other failures (`Phase::Failed`) keep *Back* and *Close*, since there the user can fix the
form or give up and carry on.

**Implementation.**

- `components/dialog.rs`, the `Phase::Expired` arm of the dialog's `view!`: drop the *Close*
  button from `modal-foot` and keep the `<a class="btn btn-primary" href="/login"
  rel="external">` (a full load, as now). The `×` in `modal-head`, `Escape` and a backdrop click
  all call `close()`: in `Phase::Expired` they should either do nothing or go to `/login` the
  same way (`hard_reload(Some("/login"))` from `components/layout.rs`), so no path leaves a
  dead page behind. Settle by checking where `close()` leaves the user today.
- Check the same pattern elsewhere: the error page (`ErrorPage` in `components/widgets.rs`,
  `sign_in` case) shows *Sign In* next to a safety button (*Back* or another region) that the
  session can't survive either; the jobs tray's `JobState::Expired` (`components/jobs.rs`,
  `i18n::job_expired`) already says *Sign in again*, check it has no dead-end button.
- The text `ErrUnauthText` (*Sign in again to continue…*) stays. No new i18n keys, unless
  the error page's change needs one.
- Tests: the dialog has no view tests; check in the browser (dry-run, dev server with
  `moonlight.conf`). Roadmap 76 noted the HttpOnly cookie can't be dropped from the page, so
  trigger it by waiting out the token, or by a short `[session]` timeout in a scratch copy of
  the settings only if the user agrees (memory: the dev server always uses `moonlight.conf`).

Decided (user, 2026-11-15): keep the `×`, for consistency with the other dialogs; in this phase
it goes to `/login` like *Sign In*.

## 122. Dialog help: long footnotes behind an (i), fuller (i) for complex fields

> 🔗 **Issue:** [#18]
>
> ✅ **Done** (2026-11-15), in three slices.
>
> **Slice 1, field footnotes.** The audit found 142 footnote keys in `Field::help` calls across
> `components/ops/*.rs` (step help lines left out); 27 were over the limit outside the
> allow-list. Each now keeps one short sentence and the rest went into a new (i) (16 keys, 18
> fields), extended where the field is complex: Store Secret, Order Key and Edit Access
> (`K::TipSecretType` … `TipExpiration`), access rules (wildcards in `path`), metadef prefixes
> (`hw:` versus `hw_`), the image URL (*web-download* fetches from the cloud), Add Rule's From
> Port and Remote Group, host routes, the listener certificate (Octavia's service user needs
> *Edit Access*) and Edit Members (`K::MembersFieldHelp` + `TipMembers`; the wizard's step line
> keeps `K::MembersHelp`). Alarm footnotes that had tips were only shortened.
>
> **Slices 2 and 3, Horizon's help.** Read from a shallow clone of `openstack/horizon` master:
> the 23 `*.help.html` step panels, the 82 `modal-body-right` descriptions and the field
> `help_text`s, adapted (not pasted) in both languages. 54 more `K::Tip…` keys (70 in all) and
> 21 intro keys:
>
> - *Launch Instance*: a tip on every field but name and description (zone, count, boot
>   source with ephemeral versus persistent, Create New Volume, volume size, delete on
>   terminate, flavor, networks, ports, security groups, key pair with `ssh-keygen`,
>   customization script, disk partition, configuration drive, server group); new step lines
>   for Source, Flavor and Security Groups.
> - Images (Create, Edit, Upload to Image): disk format, kernel and ramdisk, minimum disk and
>   RAM, visibility, protected, metadata. *Create Volume*: source, type, size, zone.
> - Trunks: intro, parent port (launch with it; Open vSwitch), admin state, subport (the
>   `ip link … type vlan` example), segmentation type (`inherit`).
> - Identity: Create User and Change Password intros, primary project, role, lock password;
>   Create Group intro.
> - Create Flavor (ID, root disk `0`, ephemeral, swap, RX/TX factor, projects), admin Create
>   Network (provider type, physical network, shared, external, MTU), subnet fields (CIDR,
>   gateway, DHCP, IPv6 mode, pools, DNS), Edit Port (port security, VNIC type; the step line
>   lost the port-security sentence, now in the tip), host aggregate step line, volume group
>   intro and volume types tip.
> - Intros from Horizon's modal descriptions (new `Dialog::intro` builder): Allocate IP (both),
>   Create Security Group, Add Rule, Change Volume Type, Create and Accept Transfer, Create and
>   Restore Backup, instance Create Snapshot, Upload to Image, Create Volume Type, QoS Spec,
>   Group Type, Manage QoS Association, volume type encryption, Import Public Key.
>
> Not taken (no Moonlight counterpart, or nothing to add): Launch Instance's Metadata and
> Scheduler Hints steps, Swift's Create Container, domains, federation (identity providers,
> mappings, protocols), credentials, allowed address pairs, DHCP agents, and the one-line
> "Edit the … details" descriptions.
>
> **Fixed on the way:** checkbox fields (`Kind::Check` in `components/dialog.rs`) never drew
> their (i), so the eight new checkbox tips were invisible; it now sits beside the label in a `.check-head`,
> outside the `<label>` so a click on it doesn't tick the box. Spanish *tú* in four texts
> became *usted*.
>
> **Guards** (`components/ops/mod.rs`): `field_footnotes_are_short_unless_they_warn` reads the
> ops sources (`include_str!`), takes the footnote keys of field `.help(…)` calls plus
> `INDIRECT_HELP` (keys passed through a variable; such calls are pinned at 7) and fails on
> any over 90 characters in English or 105 in Spanish unless it is on `LONG_FOOTNOTES` (the
> allow-list below), each of which must still be in use; `every_tip_is_used_and_fits_its_popover`
> fails on a `K::Tip…` key no dialog uses or one over 10 lines. The rule is in `AGENTS.md`'s
> *Add a dialog field* recipe. Checked in the browser (dry-run, nothing submitted, English,
> light theme): every Launch Instance step shows its line and tips; the Configuration Drive
> and Boot Source tips open on keyboard focus with lists, bold, italics and code; Create
> Security Group shows its intro. Spanish and the dark theme were not checked in the browser.

**Goal.** Make field help consistent across dialogs. Today most fields carry their whole
explanation as a footnote under the input (`Field::help`), some of them two or three sentences
long, which makes dialogs tall and hard to scan, while only the alarm dialog and two others use
the (i) beside the label (`Field::tip`). The user's rule (2026-11-15):

- **Too verbose a footnote moves to an (i).** The field keeps a short footnote (one short
  sentence, or none) and the rest goes into the tip.
- **Complex fields get more, not less:** extend the explanation (formats, examples, what
  OpenStack does with it) and put it in the (i), as the alarm fields already do.
- **Not every long footnote should move.** What the user must not miss stays visible even when
  long. The user's example: the *Key Pair* wizard's notes (`K::GeneratedKeyHelp`: the private
  key is downloaded only once; `K::PublicKeyHelp`: the accepted formats) stand out better as
  footnotes than hidden behind an (i).
- **Step help and page hints stay shown** (`Step::help`, e.g. `K::EditPortInfoHelp`,
  `K::DetailsHelp` in *Launch Instance*; page hints such as the Template Generator's
  `K::TgCanvasHelp`): only field footnotes are in scope.
- **Bring in Horizon's contextual help** (user, 2026-11-15), which Moonlight never took into
  account: make more fields and steps verbose with what Horizon explains. In Horizon's wizards
  (Angular) each step has a help panel that opens from an icon at the top right of the step;
  Django modals and workflows show a *Description* column beside the form; Django fields show
  their `help_text` behind a (?) by the label.

Where Horizon keeps that help (a shallow clone of `openstack/horizon` master, 2026-11-15):

- **Wizard step help, 23 files** `*.help.html`: *Launch Instance*, one per step
  (`dashboards/project/static/dashboard/project/workflow/launch-instance/<step>/<step>.help.html`:
  details, source, flavor, network, networkports, security-groups, keypair, configuration,
  server-groups, scheduler-hints, metadata); images (`static/app/core/images/steps/`:
  create-image, edit-image, update-metadata, create-volume); trunks
  (`static/app/core/trunks/steps/`: details, parent-port, subports); Swift
  `containers/create-container.help.html`; Identity users (`info.create`, `info.password`,
  `info.update`) and domains (`info.help.html`). Example, `source.help.html`: which boot sources
  give ephemeral and which persistent storage, and what *Create New Volume* and *Delete Volume
  on Instance Delete* do.
- **Modal descriptions, 83 templates** with `{% block modal-body-right %}` (e.g.
  `admin/images/templates/images/_create.html`, `admin/rbac_policies/…/_create.html`,
  `admin/volume_types/…/_create_qos_spec.html`).
- **Workflow step descriptions, 49** `help_text = …` in workflow `Action.Meta`
  (`dashboards/*/workflows.py`).
- **Field help, 115** `help_text=` on form fields (`forms.py`, `workflows.py`).

Horizon's text is Apache-2.0: adapt it to Moonlight's wording and to what Moonlight's dialog
actually does (fields differ), in English and Spanish; don't paste it.

**Implementation.**

Slices, in order:

1. **Field footnotes** (the rule above). Audit and the guard test below.
2. **Horizon's step help and form descriptions, spread over what exists** (user, 2026-11-15:
   no Horizon-style "big (i)" on the dialog). What explains one field goes into that field's
   (i) (`Field::tip`): e.g. `source.help.html`'s boot sources and *Create New Volume* into
   *Source*'s tip in *Launch Instance*. Overview text that belongs to no single field (what a
   trunk is, ephemeral versus persistent storage in general) goes into the help line under the
   step's title, which wizards already show (`Step::help`, rendered as `p.step-help` at the top
   of the body in `components/dialog.rs`), or, in a one-step dialog, into its intro line
   (`Dialog::intro`, `p.intro`); shortened when Horizon's runs long, since that line is always
   shown. A field tip stays at about 6 to 8 lines or list items: when a step's text runs
   longer, split it across that step's fields. Matching Moonlight wizards: *Launch Instance*
   (`ops/instances.rs`, steps in `launch_with`), *Create/Edit Image* and *Update Metadata*
   (`ops/images.rs`), *Create Volume* from an image (`ops/volumes.rs`,
   `create_volume_dialog`), trunks (`ops/trunks.rs`, `create_trunk_dialog`), users and change
   password (`ops/identity.rs`); then Horizon's modal descriptions and workflow `help_text` for
   the dialogs Moonlight has (map each Horizon form to its `ops::*_dialog`, listing the ones
   with no counterpart).
3. **Field tips from Horizon's field `help_text`** where Horizon says more than Moonlight's
   footnote: fold it into the field's (i). Slices 2 and 3 can go together, dialog by dialog.

Details:

- The field mechanism exists: `Field::tip` (`components/dialog.rs`), rendered by
  `widgets::InfoTip` beside the label (`position: fixed`, hover and keyboard focus,
  `aria-describedby`); its text takes lines, list items (a leading `- `) and inline bold,
  italic and code (`widgets::tip_blocks`, `widgets::tip_inline`, tested). A field can have both
  a short `help` and a `tip`. Examples to follow: `components/ops/alarms.rs` (`K::Tip*` keys),
  `ops/images.rs` (*Architecture*: its help became a tip), `ops/firewall.rs`.
- Audit the about 170 `*Help` / `*Hint` keys in `i18n.rs` used by `.help(…)` across
  `components/ops/*.rs` (sort by English length; about 40 are over 95 characters). Sort each
  into: keep as footnote (short, or on the allow-list), shorten the footnote and move the rest
  into a tip, or extend into a tip (complex field). First candidates, by length:
  `SecretTypeHelp`, `PayloadFormatHelp`, `AlgorithmHelp`, `CipherModeHelp`, `AclUsersHelp`,
  `ContainerSecretsHelp`, the expiration helps (`ops/key_manager.rs`); `AccessRulesHelp` with
  its `help_code` example, `AppCredHelp` (`ops/identity.rs`); `SourceHelp`
  (`ops/instances.rs`); `PortFromHelp` and the rest of *Add Rule* (`ops/security_groups.rs`,
  each field got a help text in roadmap 61); `HostRoutesHelp` (`ops/networks.rs`);
  `PrefixesHelp` (`ops/admin_storage.rs`); `L7PoliciesHelp`, `MembersHelp`,
  `LbCertificateHelp` (load balancers).
- New text lives in new `K::Tip…` keys (English and Spanish), the shortened
  footnote in the existing `…Help` key. Write a short rule into `AGENTS.md`'s dialog-fields
  recipe (footnote, field (i), step help line, the allow-list) so new dialogs follow it.
- Tests: a guard over the dialogs' fields that no footnote passes the limit unless it is on the
  allow-list, the way `ops/alarms.rs` checks every alarm field has a help; the tip-markup tests
  cover the new tips. Browser check (dry-run): open the changed dialogs, each (i) by hover and
  keyboard, the step help lines across steps, in both languages and themes.

Decided (user, 2026-11-15):

- The footnote limit is about 90 characters.
- Step help and page hints stay shown; Horizon's overview text joins them, shortened if long.
- No dialog-level (i) like Horizon's: its help goes into the field tips and the step help line.
- **The allow-list** (footnotes that stay visible however long, because they warn about a
  consequence or a precondition to read before submitting): `K::GeneratedKeyHelp` and
  `K::PublicKeyHelp` (*Key Pair*), `K::ImageFileHelp` (*don't close or reload this tab*),
  `K::UnrestrictedHelp` (the credential can create others), `K::DeleteGroupVolumesHelp` (also
  deletes the volumes), `K::ResetStatusHelp` (changes only Cinder's record),
  `K::MigrateHelp` (the data is copied, slow) and `K::IncrementalBackupHelp` (needs an earlier
  full backup).

## 123. *Launch Instance*: `[launch] hide_create_volume` hides *Create New Volume*

> ✅ **Done.** `LaunchPrefs.hide_create_volume` (`src/prefs.rs`, default `false`). The dialog
> engine got a field flag, `Field::fixed()` (`src/components/dialog.rs`): a fixed field is never
> rendered (`FieldView`'s `shown`), yet it counts as active, so the submit (now the pure
> `submitted()`), `show_if` rules, `on_change` and `.check` read its value as if the user had
> left it alone. `launch_with` marks `create_volume` fixed when the setting is on, so *Volume
> Size* and *Delete Volume on Instance Delete* follow `create_volume` and the spec sends it; rows'
> *Launch* buttons go through `launch_with` too. UI only, as decided. `LaunchPrefs::warning()`
> (`hide_create_volume` with `create_volume = false`) is logged by `main.rs` at start-up. Docs in
> `moonlight.conf.example`, `moonlight.conf` and `CONFIGURATION.md`. Tests:
> `hide_create_volume_fixes_the_configured_choice` (both values: field fixed, volume rows shown
> only for `true`, `LaunchSpec.create_volume` and `volume_size_gb` as configured),
> `fixed_fields_are_submitted_while_their_rules_hold`,
> `hiding_create_volume_without_volumes_is_warned_about`. Both clippy variants and rustdoc clean,
> 630 tests passed. Checked in the browser by the user (2026-11-16).

**Goal.** `[launch] create_volume = true` only preselects *Create New Volume* = *Yes* in the
*Source* step; users can still switch it to *No* and boot an image on the hypervisor's local
disk. The operator needs the choice to be fixed: a new key `[launch] hide_create_volume` (default
`false`) removes the *Create New Volume* row from the wizard, while `create_volume` still decides
what is sent. With `create_volume = true` every image or instance-snapshot launch boots from a
new volume (*Volume Size* and *Delete Volume on Instance Delete* stay shown); with `false` it
always boots from the image and those two rows never appear. Horizon has the same key,
`LAUNCH_INSTANCE_DEFAULTS['hide_create_volume']` (default `False`), which hides the switch and
keeps `create_volume`'s value.

**Implementation.**

- `src/prefs.rs`, `LaunchPrefs`: add `hide_create_volume: bool` (default `false`, doc comment
  naming Horizon's key), extend the `Default` impl and the prefs test near line 561.
- `src/components/ops/instances.rs`, `launch_with` (around line 116): the field cannot simply
  get `show_if(|_| false)`, because the dialog submits only *visible* fields (`active` /
  `visible` in `src/components/dialog.rs`, around lines 770 and 839), and `creates_volume`,
  `boots_from_volume` and the submit closure read `create_volume` from the values. Two options:
  - drop the field when hidden, and make the rules read the setting: the submit closure
    captures `p.create_volume` (`let create_volume = source == BootSource::Image && fixed`),
    but `creates_volume` is a `fn(&Vals) -> bool` used by `show_if` and `.check`, so it can't
    capture; `launch_with` would have to inject the value another way;
  - or (simpler, likely) add a field flag in `dialog.rs`, e.g. `Field::fixed()` /
    `.hidden()`: never rendered, but always counted as active and submitted with its default.
    Then `launch_with` adds `.hidden()` to `create_volume` when `p.hide_create_volume`, and the
    rest of the wizard (`show_if(creates_volume)`, `raise_volume_size` on `"create_volume"`,
    `.check`) keeps working unchanged. Check the wizard's step summary/review and the dry-run
    preview don't list the hidden field as an editable row.
- `launch_from` (rows' *Launch* / *Launch as Instance*) goes through `launch_with`, so it follows
  the setting with no extra work.
- Server side: no enforcement in `run_action` (decided, see below); the setting only shapes
  the wizard.
- Settings load (`src/server/settings.rs`): when `hide_create_volume = true` and
  `create_volume = false`, log a warning at startup (every image launch then uses the
  hypervisor's local disk, with no way to choose a volume); still accepted.
- Config docs: `moonlight.conf.example` and `moonlight.conf` (`[launch]`, after
  `create_volume`, with a comment), `CONFIGURATION.md` (Launch Instance table, Horizon key
  `LAUNCH_INSTANCE_DEFAULTS['hide_create_volume']`), and the settings test in
  `src/server/settings.rs` (around line 1464) if it lists `[launch]` keys.
- Tests: in `launch_wizard_follows_the_launch_settings`, `hide_create_volume = true` with
  `create_volume` both `true` and `false`: the field is not rendered, the built `LaunchSpec`
  has the configured `create_volume`, *Volume Size* shows only for `true`; a settings test for
  the warning.

Decided (user, 2026-11-16): UI only, no server-side enforcement; `hide_create_volume` with
`create_volume = false` is allowed but warned about when loading the settings.

## 124. Compute › Instances: a *Show deleted* toggle next to the filter box

> ✅ **Done.** Tested OK in the browser by the user (2026-11-16). One change from the plan
> below: admins use `changes-since` too, not `deleted=true`, because `deleted=true` lists
> *only* deleted servers and the toggle adds them to the live ones. What exists:
>
> - Server: `paging::deleted_since` picks the `changes-since` (admins: `SINCE_EVER`, the
>   epoch; others: now − `[ui] deleted_instances_days`; `0` = none), from the token's roles
>   (`os::token_is_admin`), never the browser. `fetch::deleted_since` / `deleted_param` add it
>   to `page_raw` and `count_rows` (paged) and to `servers_since` / `all_servers` (whole lists,
>   `page_size = 0`); `api::list_instances` and `list_admin_instances` pass it through.
> - Setting: `Prefs.deleted_instances_days` (default 7), `[ui] deleted_instances_days` in
>   `settings.rs`, `moonlight.conf.example`, `moonlight.conf`, `CONFIGURATION.md`.
> - Query string: `ListQuery.deleted` read from `deleted=1` (`pager::query_of`); a new filter
>   or sort keeps it (`KEPT`, and a hidden input in the filter's GET form); `with_deleted`
>   toggles it and drops the marker.
> - Toggle: `pager::show_deleted` (an `aria-pressed` button, before the filter; hidden from
>   non-admins when the window is `0`; tip `K::ShowDeletedHelp` for admins,
>   `i18n::show_deleted_tip` with the days for others), placed by `paged_table` and
>   `paged_extra` (paged and whole lists) on Project › Instances and by `AdminInstancesPage`.
> - Deleted rows: `Instance::is_deleted` (`DELETED` only; `SOFT_DELETED` keeps its actions);
>   `ops::allowed` returns nothing for them, `is_busy` is false (no polling, no task bar),
>   `pages::instances::name_cell` shows plain text with no link, `select_key` gives no checkbox.
> - Tests: `show_deleted_asks_nova_for_changes_since`,
>   `show_deleted_survives_filters_and_sorts_and_drops_the_marker`,
>   `deleted_rows_cannot_be_picked`, `deleted_instances_days_reaches_the_browser`, and new
>   asserts in `allowed_actions_follow_horizon` and the `is_busy` test. Both clippy variants
>   clean, 634 tests passed (2026-11-16).
>
> Browser, Project › Instances on the test cloud (2026-11-16): the toggle sits before the filter
> at the same 34 px height as the filter box and *Refresh* (not `btn-sm`, which looked thin),
> pressed while on; `?deleted=1` listed 90 rows, the deleted ones with plain names, a greyed
> checkbox and no actions.
>
> Not measured by Moonlight's own checks: paging with `marker` through many deleted rows, and a
> member token's `changes-since` window; worth a look if a cloud reports odd pages.

**Goal.** A *Show deleted* button (a toggle, pressed while on) in the Instances toolbar, just
before the filter box. When on, the list also shows the instances that were deleted and that
Nova still keeps in its database (until an operator runs `nova-manage db
archive_deleted_rows`): useful to find out what an instance was (name, flavor, image, IPs, host,
owner) after it is gone. Deleted rows show the *Deleted* status (`DELETED` / `SOFT_DELETED`,
already mapped in `i18n.rs` and `widgets.rs`), have no row actions and no bulk checkbox, and
their name is plain text instead of a link to a detail page that would 404. The toggle lives in
the page's query string (e.g. `?deleted=1`), so it survives refetches, paging and reloads.
Horizon has no such button (its lists never show deleted servers); the usage report (item 36)
is the only place deleted instances appear.

**Implementation.**

- Nova (read in `nova/api/openstack/compute/servers.py` `_get_servers` and the api-ref,
  2026-11-16; still to confirm on ttcp-dev with an admin and a member token):
  - `deleted=true` works only for admin tokens; for anyone else Nova silently ignores it
    (the api-ref: "If non-admin users specify this parameter, it is ignored").
  - `status=DELETED` is refused with 403 *Only administrators may list deleted instances*
    for non-admins.
  - `changes-since` / `changes-before` skip Nova's default `deleted=False` filter with no admin
    check, so they return recently deleted servers to any user, scoped to their project.
  - `GET servers/{id}` (`show`) goes through `common.get_instance` with no `read_deleted`:
    most likely a 404 for a deleted server, admin or not (`compute_api.get` not read).
  - `SOFT_DELETED` servers (with `reclaim_instance_interval`) are in the normal list already.
- `src/model/mod.rs`, `ListQuery`: add `#[serde(default)] pub deleted: bool`; read and write it
  in `use_list_query` with the other query-string keys (`marker`, `f`, `q`, sort), and reset
  the marker when it changes, like the filter does.
- `src/server/fetch.rs`: `list_request` / `page_raw` add `("deleted", "true")` to the Nova
  params for `PagedList::Instances` when `q.deleted`; the whole-list fetchers `instances` and
  `admin_instances` (via `servers` and the `servers/detail?all_tenants` call near line 2230)
  need the same, so the toggle also works with `page_size = 0`. Images of deleted rows may
  be gone too: `images_by_ids` already tolerates misses (`soft`).
- `src/api.rs`: `list_instances` (line ~352) and `list_admin_instances` (line ~1377) pass `q`
  through; `list_instances` turns `deleted` into `changes-since` for non-admin tokens.
- Pages: `InstancesPage` (`src/pages/instances.rs`) and `AdminInstancesPage`
  (`src/pages/admin.rs`) pass the toggle through `DataTable`'s `extra` prop (toolbar
  controls before the filter, `src/components/table.rs` line ~293). Rows with status
  `DELETED`: no menu, no checkbox (the `select` closure), name without `<A>`; `poll_while_busy`
  must not poll on them. The server picks `deleted=true` or `changes-since` from the token's
  roles (see *Decided*), not the client.
- i18n: `ShowDeleted` ("Show deleted" / "Mostrar eliminadas") and a tip on what Nova keeps.
- Tests: `list_request` sends `deleted=true` only when asked (paging tests in
  `src/server/paging.rs`); `ListQuery` round-trips `deleted` through the query string; the
  row-action / checkbox rules skip deleted rows. Browser: toggle on Admin › Instances on
  ttcp-dev, dry-run.

Decided (user, 2026-11-16):

- Both pages, Project › Compute › Instances and Admin › Compute › Instances.
- Admin tokens (on either page) send `deleted=true`: every deleted server Nova keeps, paged
  like the rest. Other users on Project get the toggle too, sending
  `changes-since=<now − window>` instead (`deleted` would be ignored), and its tip says it
  covers only that window. The window is a new setting, `[ui] deleted_instances_days`
  (default `7`; `src/prefs.rs`, `moonlight.conf.example`, `moonlight.conf`, `CONFIGURATION.md`;
  `0` could hide the toggle for non-admins). `changes-since` also returns servers that merely
  changed in the window, which the list shows anyway; check it pages with `marker`.
- Deleted rows: plain-text name, no detail page (Nova's `show` most likely 404s), no actions.

## 125. Login page: an eye icon instead of the *Show* / *Hide* text to reveal the password

> ✅ **Done.** `button.btn-reveal` in `src/pages/login.rs` now holds two inline SVGs (eye /
> eye-off, picked by `reveal`), with `aria-pressed`, `aria-label` and a `title`; `ShowPassword` /
> `HidePassword` are the full labels ("Show password" / "Hide password", Spanish too). In
> `style/main.css` the button sits inside the field (absolute, right end, `padding-right` on the
> input), borderless, `--ink-2` to `--ink` on hover, `--accent` when pressed, a `:focus-visible`
> outline, 32×32 px (44×44 under the 720 px breakpoint). Both clippy variants clean, 634 of 634
> tests pass. Checked in the browser by the user (the reveal toggle works). Not
> checked: phone width and `password_reveal = false`. The other password inputs are unchanged.

**Goal.** The button next to the login page's password field shows an eye icon instead of the
words *Show* / *Hide*: an open eye while the password is hidden, a struck-through eye while it
is shown. It sits inside the field, at its right end (like Horizon's login, whose `fa-eye` /
`fa-eye-slash` toggle lives in the input), so the field keeps the width of the username one
above it. The icon reacts to the pointer and keyboard: hover and focus-visible states, pressed
state from `aria-pressed`, and it keeps a comfortable touch target on phones. Screen readers
still hear *Show password* / *Hide password*, and `[login] password_reveal = false` still hides
it.

**Implementation.**

- `src/pages/login.rs` (the `password-field` span near line 161): replace the text child of
  `button.btn-reveal` with two inline SVGs (24×24 `viewBox`, `stroke="currentColor"`,
  `aria-hidden="true"`, in the style of the icons in `src/components/layout.rs` and
  `datetime.rs`), the eye and the eye-off, picked by `reveal.get()`. Keep `aria-pressed` and
  the `aria-label`, and add a `title` with the same text for the mouse tooltip.
- i18n (`src/i18n.rs` line ~1228): `ShowPassword` / `HidePassword` are only used here; make
  them the full labels, "Show password" / "Mostrar contraseña" and "Hide password" / "Ocultar
  contraseña", since no visible word is left next to the field.
- `style/main.css` (`.password-field`, `.btn-reveal`, line ~995): position the button inside
  the input (`.password-field { position: relative }`, the button absolutely placed at the
  right, the input with `padding-right` for it), no border, `color: var(--ink-2)` turning to
  `var(--ink)` on hover, a `:focus-visible` outline, at least 32×32 px of hit area (larger
  under the existing mobile breakpoint), and a short transition on colour. Check both themes
  and the background image of item 114.
- Open question: the other password inputs (`src/components/dialog.rs` line ~1431, *Launch*'s
  admin password, `src/pages/stack_launch.rs` line ~332) have no reveal button; this item
  covers only the login page unless the user wants a shared component for all of them.
- Tests: none for the markup beyond `cargo clippy` for both targets; browser check on the
  login page in light and dark, desktop and phone width, with keyboard (Tab, Space toggles,
  focus ring) and with `password_reveal = false`.

## 126. 🐞 FIX: *Create Subnet*: *Disable Gateway* leaves the *Gateway IP* value in the field

> ✅ **Done.** The `gateway` field of `subnet_fields` (`src/components/ops/networks.rs`) has a
> `show_if` that hides it while `no_gateway` is ticked, so it is not shown nor submitted; this
> settles the open question below in favour of hiding (the typed value comes back if the box is
> unticked). One change covers *Create Network*, Admin *Create Network* and *Create Subnet*.
> Test `disable_gateway_hides_the_gateway_ip_and_ignores_a_stale_value` (the rule, and a stale
> `gateway` with `no_gateway` still yielding `Some("")`). Both clippy variants clean, 636 of 636
> tests pass. Not checked in the browser.

**Goal.** In every dialog that creates a subnet, ticking *Disable Gateway* must take the typed
*Gateway IP* out of play: today the text stays in the field (and in the form's values) although
`subnet_spec` ignores it and sends an empty `gateway_ip`. The user sees an address that will not
be used, and unticking the box brings it back by surprise. Horizon's *Subnet Details* tab
disables the field while the box is ticked.

**Implementation.**

- `src/components/ops/networks.rs` (`subnet_fields`, the `gateway` and `no_gateway` fields near
  line 25): hide the `gateway` field while `no_gateway` is ticked, with
  `.show_if(|v| !v.get("no_gateway").is_some_and(|x| x == "true"))` (a hidden field is not
  submitted, see `visible` in `src/components/dialog.rs`); check the string the checkbox stores
  (`Vals::flag`). The same fields serve *Create Network* (wizard), Admin *Create Network* and
  *Create Subnet*, so one change covers all.
- Open question: hide the field (simplest, supported by `show_if`) or show it disabled and
  cleared. Hiding keeps the typed value if the box is unticked again; if the user wants it
  emptied, add an `on_change` on `no_gateway` that clears `gateway` (see how other fields use
  `on_change`).
- `subnet_spec` already sends `Some("")` for `no_gateway` (test near line 916), so the server
  side needs no change; add a test that a stale `gateway` value with `no_gateway` ticked still
  yields `Some("")`.
- Browser check, dry-run only: *Create Network* with a subnet, tick *Disable Gateway* after
  typing an IP, the field goes away; untick, it is back; Admin › *Create Subnet* too.

## 127. Router detail: show the external gateway's QoS policy

> ✅ **Done.** `RouterDetail.gateway_qos: Option<Ref>` (`src/model/detail.rs`), filled by
> `mapping::router_detail`, which takes the policy as read (`None` → the ID stands in for the
> name). `fetch::router_detail` does one `qos::policy::get` only when
> `external_gateway_info.qos_policy_id` is set, and a failure is soft. `router_overview`
> (`src/pages/details.rs`) shows a *QoS Policy* row in the *External Network* card, gated by
> `needs::QOS_GATEWAY`: the plain name (not a link, by the user's choice, 2026-11-17), the ID as
> tooltip, `-` without a policy. Test `router_detail_names_the_gateway_qos_policy` (named,
> unreadable, null policy, null gateway). Both clippy variants clean, 636 of 636 tests pass.
> Not checked in the browser (a router with a gateway policy on the test cloud, and one
> without).

**Goal.** *Project › Network › Routers › detail*, *External Network* card, shows the *QoS
Policy* applied to the router's gateway (`external_gateway_info.qos_policy_id`, Neutron's
`qos-gateway-ip` extension), by its name (the ID is optional, as a copyable secondary value or
a tooltip), and `-` when the router has none. Hidden when the extension or the `qos` plugin is
off, as the *QoS Policy* field of *Create Router* is. A policy that cannot be read (another
project's, not shared) shows its ID.

**Implementation.**

- `src/model/detail.rs`: add `gateway_qos: Option<Ref>` (or `(id, Option<name>)`) to
  `RouterDetail`; `src/server/mapping/network.rs` `router_detail` (line ~603) reads
  `gw.qos_policy_id` through `s_ne`; take the policy name as a new argument.
- `src/server/fetch.rs` `router_detail` (line ~1992): when the router has a `qos_policy_id`,
  resolve the name with a single `qos::policy::get` (as `qos_policy` at line ~1484 does), run
  after the router fetch, soft on failure (fall back to the ID). No fetch when there is none.
- `src/pages/details.rs` `router_overview` (line ~452): a `<Kv label=K::QosPolicy>` in the
  *External Network* card, the name as plain text (no link to the QoS policy page, decided by
  the user, 2026-11-17); show only when `needs::QOS_GATEWAY` is met (see `routers.rs` line 23).
- Tests: mapping with a gateway holding `qos_policy_id`, without it and with a null gateway;
  the router detail test fixture in `src/server/mapping/network.rs` gets the new field.
- Browser check on the test cloud (read-only): a router whose gateway has a policy, one without.

## 128. 🐞 FIX: *Create User* closes unexpectedly, or fails with *no id returned*

**Goal.** Creating a local Keystone user (Admin › Identity › Users, *Create User*; seen on the
pokemon project of the test cloud) must always end the same way: the dialog stays open until the
user chooses, and the result is either success or a faithful error. Two symptoms reported, both
intermittent: (1) the dialog closes by itself before the user finishes; (2) the error
*user created but no id returned*, which is misleading (the user exists, so a retry hits a name
conflict) and, when a primary project and role were given, skips the role grant that follows.

**Implementation.** Not reproduced yet; leads from reading the code:

- *No id returned* is `Exec::create` in `src/server/actions/mod.rs` (line ~362):
  `created_id` reads a top-level `id` (plus `stack.id`, `alarm_id` and the Barbican refs).
  `user_create` (`src/server/actions/identity.rs`, line ~191) sends a `JsonRequest` to
  `POST /users`, whose answer is Keystone's `{"user": {"id": …}}`, and `JsonRequest` returns
  the raw body. Check what the response really is on the test cloud (a dry-run does not show
  it: it returns a placeholder id) and add the `user` wrapper (a general `{"<what>": {"id"}}`
  fallback is an option) to `created_id`, with a test in `created_ids_of_every_create_response`.
  If that already works, the intermittency points at a response without a body or an id in a
  proxy-modified answer: log the body (secrets masked) when no id is found.
- Whatever the cause, the order matters: the role grant after `x.create` is lost when the id
  is missing. Where the create succeeded but the id is unknown, fall back to
  `GET /users?name=<name>&domain_id=<domain>` before failing, or report the partial success
  (user created, role not granted) instead of a plain error.
- *Dialog closes unexpectedly*: `create_user_dialog` (`src/components/ops/identity.rs`, line
  ~250) is a plain form; the dialog closes through `dialogs.current.set(None)` in
  `src/components/dialog.rs` (`close`, line ~1013, and after a successful run). Candidates:
  a `dialogs.current.set(...)` from another source while the user types (the Users list
  refetch via `data_version`, a session or capability refresh re-running the panel), or the
  `Expired` phase reloading to `/login`. Reproduce in the browser against the test cloud with
  the console and network tabs open (dry-run, do not submit), note the moment it closes and
  what ran just before; fix the cause, not the symptom, and keep typed values on a refetch.
- Tests: `created_id` for `{"user": {"id": …}}`; the id fallback if built; for the dialog, a
  unit test only if the cause turns out to be testable outside the browser.
- Open questions: does it depend on the domain or on the project's auth (federated or
  multi-domain pokemon)? Does the user appear in the list after the error?

## 129. A *CLI equivalent* in the result dialog: the `openstack` commands for a creation

> 🔗 **Issue:** [#19]
>
> 🚧 **In progress.** Built: `src/model/cli.rs`, `cli_equivalent(&OsAction) -> Vec<String>`
> for `ServerLaunch`, `NetworkCreate`, `AdminNetworkCreate`, `RouterCreate` and
> `AdminRouterCreate` (anything else: empty); commands are multi-line with `\` continuations,
> words single-quoted when needed. A chain (network then subnet, router then its gateway QoS
> policy through `router set --qos-policy`) captures the ID in `NETWORK_ID` / `ROUTER_ID`
> (`$(… -f value -c id)`); a single command is plain. Boot from a new volume, a volume or a
> snapshot is `--block-device source_type=…`; the admin password prints as `<password>` and
> the script as `--user-data ./user-data.txt`. `ActionOutcome.cli` (`#[serde(default)]`) is set
> in `run_action` (`src/api.rs`) only with the new `[ui] show_cli` (default `false`;
> `settings.rs`, `config.rs`, `moonlight.conf.example`, `moonlight.conf` (on),
> `CONFIGURATION.md`); not part of `ActionOutcome::shown`, which stays about the REST requests.
> UI: `CliEquivalent` in `src/components/dialog.rs` under `RequestList`, a `<details
> class="cli-equivalent">` closed by default with a one-line explanation and a `<pre>` with a
> copy icon in its top right corner (`.cli-copy`) that turns into a green check for 1.5 s
> (`K::CliEquivalent` = *Command Line equivalent*, `K::CliEquivalentHelp`, both languages;
> user's changes, 2026-11-17; CSS in `style/main.css`).
> Eight tests in `cli.rs` (exact text of each case, quoting, masked secrets, unsupported
> action) plus the `show_cli` setting test; both clippy variants clean, 644 of 644 tests
> pass. Browser check (2026-11-18, test cloud with writes on, throwaway resources created and
> deleted with the user's go-ahead): *Create Network* with a subnet, *Create Router*, *Launch
> Instance* (boot from a new 1 GB image volume: `--block-device source_type=image,…,
> volume_size=1,delete_on_termination=false`, flavor by ID) and the delete dialogs of an
> instance, a network and a router all show the *Command Line equivalent* item closed, open to
> the right commands, and the copy icon turns into the check with the exact text in the
> clipboard; phone width (390 px) fine. Deletion (`ServerDelete`, `NetworkDelete`,
> `RouterDelete`, `VolumeDelete`, alone or in a `Batch`: one `openstack <kind> delete <id>…`
> command, mixed kinds one per item; test `deleting_instances_networks_and_routers_…`) and
> `VolumeCreate` (`openstack volume create --size … [--image|--snapshot|--source] [--type]
> [--availability-zone] [--description] [name]`, name omitted when empty; test
> `volumes_are_created_and_deleted`; options checked against 10.5.0; volume dialogs not tried
> in the browser, only the unit tests). CLI option names checked
> against `python-openstackclient` 10.5.0 (`--help`): all exist; `--config-drive true` is
> deprecated, so `--use-config-drive` is printed. An empty subnet name prints a trailing `''`
> on purpose (the positional name is required). The volume the launch created
> (`delete_on_termination=false`) was deleted too: nothing is left on the test cloud.
> More actions (2026-11-23, `simple_command` and `rule_create` in `cli.rs`; unit tests only, the
> dialogs are the same ones already checked in the browser): the instance lifecycle (`server
> start|stop|pause|unpause|suspend|resume|lock|unlock|shelve|unrescue`, `reboot --soft|--hard`,
> `unshelve [--availability-zone]`, `rescue [--image]`, `set --name`, `image create --name`,
> `resize --flavor`, `resize confirm|revert`, `rebuild --image`, `add|remove volume`), floating
> IPs (`floating ip create` project and admin, `set --port`, `unset --port`), security groups
> (`create`, `rule create` with `--dst-port n|min:max`, `--remote-ip|--remote-group`), key pairs
> (the private key goes to `./name.pem`, the typed public key to `./name.pub`, never printed),
> server groups, `volume set --size`, `volume snapshot create`; and the deletion of images,
> subnets, ports, volume snapshots, security groups and rules, server groups, key pairs and
> floating IPs joins the one-command-per-kind delete. Options not run against a real
> `openstack` (not installed here). 658 of 658 tests pass, both clippy variants clean.
> Router, port and Octavia actions (2026-11-23, tests `routers_gateways_ports_and_forwardings`,
> `a_load_balancer_wizard_is_a_chain_through_variables`,
> `octavia_parts_are_created_edited_and_deleted`; unit tests only): `router set|unset
> --external-gateway`, `router add subnet`, `router remove port` (by the port, as the dialog),
> `router set|unset --route destination=,gateway=`, `--no-route` for *Set routes*, and the router
> edit (`--name`, `--enable|--disable`, SNAT through `--external-gateway … --enable-snat`,
> `--distributed|--centralized`, `--ha|--no-ha`); `port create`, `port set` (security groups
> as `--no-security-group` then one `--security-group` each), `floating ip port forwarding
> create|set|delete`. Octavia (`openstack loadbalancer …`, python-octaviaclient): the wizard is a
> chain (`LB_ID`, `LISTENER_ID`, `POOL_ID` captured with `-f value -c id`, `--wait` on each
> part so the next sees an active balancer, the pool hangs from the balancer when there is no
> listener); create, `set` and delete of listeners, pools, members (`member … <pool> <id>`) and
> health monitors, `loadbalancer delete [--cascade]`, and the listener, pool and monitor
> deletes join the one-command delete. Options written from the client's documentation, not
> run (no `openstack` here). 661 of 661 tests pass, both clippy variants clean.
> **Left:** the dark theme; the Octavia L7 policies and rules and *Set pool members*;
> volume metadata/retype/upload to image, backups, QoS, Heat, and the Admin actions.

**Goal.** The result dialog of an action (dry-run or done) lists the REST requests today. Next
to them it gets a collapsed *CLI equivalent* item, closed until clicked, holding the
`openstack` command line(s) that do the same thing, ready to copy. First scope: *Launch
Instance*, *Create Network* (with its optional subnet) and *Create Router* (project and Admin
variants where cheap); any other action shows no such item. Useful to learn the CLI, to script
what was just done and to compare with Horizon's own *Launch* help.

**Implementation.**

- A pure function in the model (testable on both targets or server-only), for example
  `src/model/cli.rs`, `fn cli_equivalent(action: &OsAction) -> Vec<String>` returning one
  command per element, empty for unsupported actions. Covered: `OsAction::ServerLaunch`
  (`LaunchSpec`, `src/model/write.rs`), `NetworkCreate` (+ `SubnetSpec`: a second
  `openstack subnet create --network <name>`), `AdminNetworkCreate`, `RouterCreate`
  (`--external-gateway`, the gateway QoS policy as a following
  `openstack router set --qos-policy`), `AdminRouterCreate`.
- Mapping to check against the CLI help of a current release: `server create --flavor --image
  | --volume | --snapshot --network | --port --security-group --key-name --hint group=
  --user-data <file> --config-drive --min --max --description --availability-zone
  --boot-from-volume <GiB>` (image source with `create_volume`), `--password` only masked;
  `network create --disable --share --external --provider-network-type …`; `subnet create
  --subnet-range --ip-version --no-dhcp --gateway none|<ip> --allocation-pool start=,end=
  --dns-nameserver --host-route destination=,gateway=`; `router create --disable`.
- Quoting: one shell-quoting helper (single quotes, escape `'`); values are IDs, which the CLI
  accepts as well as names. Never print secrets: the admin password becomes `<password>`
  (as `mask_secrets` does for the REST body), the customization script a placeholder
  (`--user-data ./user-data.txt`, with a note that the file is the one typed).
- Plumbing: `ActionOutcome` (`src/model/write.rs`) gets `#[serde(default)] pub cli:
  Vec<String>`, filled where the outcome is built in `src/server/actions/mod.rs` (the action
  is at hand; for a batch, per item or none). Its own setting, `[ui] show_cli` (decided, user,
  2026-11-17; default `false` like `show_requests`, independent of it): `ActionOutcome::shown`
  takes it too and clears `cli` when off. New in `src/prefs.rs`, `moonlight.conf.example`,
  `moonlight.conf` and `CONFIGURATION.md`, next to `show_requests`.
- UI: `Outcome` in `src/components/dialog.rs` (line ~1268), below `RequestList`: a
  `<details class="cli-equivalent">` with a `<summary>` *CLI equivalent* / *Equivalente en la
  CLI* (i18n, both languages), a `<pre>` with the commands and a copy button (`Copyable`).
  Closed by default; style in `style/main.css` like `.requests`.
- Tests: one per action, asserting the exact command text (image launch, boot from volume,
  two networks plus a port, no gateway subnet, router with and without gateway and policy), the
  quoting of a name with spaces and a quote, the masked password, and that an unsupported
  action yields nothing. Browser check, dry-run only: the three dialogs, item closed, opens,
  copy works, phone width.
- Decided (user, 2026-11-17): a chain of commands (network then subnet, router then its
  gateway policy) passes the new ID through a shell variable (`NETWORK_ID=$(openstack network
  create … -f value -c id)`, then `--network "$NETWORK_ID"`); a single command stays a plain
  one-liner, with no variables. The commands are shown for a real run too, not only dry-run.

## 130. Image metadata pills under the image's name (list and *Launch Instance*)

> ✅ **Done.** `[images] pills` (`ImagePrefs.pills`, `src/prefs.rs`, default empty; trimmed, blanks
> and repeats dropped in `src/server/settings.rs`). Pure `image_pills(keys, get)` and
> `Image::pills_for` and the `Image.pills` field in `src/model/compute.rs`; `Choice.tags`
> (`src/model/choice.rs`) filled by
> `image_choices(raw, snapshots, pills)` (`src/server/mapping/choices.rs`, Glance's core fields
> are never metadata; callers in `src/server/fetch.rs` pass the config). Widget
> `widgets::ImagePills` (`.image-pill` in `style/main.css`: outlined, neutral, ellipsis at 18em);
> `title` is the property name, or `key: value` for a value over 24 characters. Used in the
> Images list's *Name* column (`src/pages/lists.rs`, from `Image.pills`, which `images_page`
> fills with the row so no session-info request is awaited) and in the first
> column of the pick table (`src/components/pick.rs`), whose filter also matches pill values.
> Docs in `moonlight.conf.example`, `moonlight.conf` and `CONFIGURATION.md`. Tests: config
> default, cleaning and wrong type; `Image::pills_for` (order, absent and empty keys, no keys);
> `image_choices` pills (core field ignored, number as text); filter matches values. Both clippy
> variants clean, 649 tests passed (`rows_carry_the_configured_pills` added). Browser (dry-run,
> dialog opened and cancelled): Images list
> shows `linux` / `20261023` pills only on images that have the property, hover titles are
> `os_type` / `os_patch_date`; the wizard's *Source* step shows them in *Allocated* and
> *Available*, and the filter `windows` finds images by pill value. Not checked: phone width and
> the dark theme. Extra (user, 2026-11-18): in the Images list, hovering the image name shows its
> description (`Image::description()`: the `description` property, else `Description`, trimmed,
> blank skipped; the link's `title`; no new request, `properties` is on the row); test
> `the_description_is_either_spelling_and_never_blank`, 650 tests passed, 22 of 24 names on the
> test cloud's list had one. Decided: no start-up warning for a pill key that
> `reserved_properties` hides
> (the server does not strip reserved keys from the list, so it would be wrong).

**Goal.** Under each image's name, a small pill per configured metadata key, showing the
property's value (`ubuntu`, `2026-10-02`), so users tell images apart at a glance (OS family,
patch date) without opening the row drawer (item 56). The keys come from a config array, for
example `[images] pills = ["os_type", "os_patch_date"]`, in that order; empty by default (no
pills). A key the image does not have shows no pill (no empty pill, no dash). On hover (`title`)
the pill shows the metadata name (`os_patch_date`). The same pills appear in the *Image Source*
(*Source*) step of *Launch Instance*, under the name in the image pick table. Horizon has
nothing like it.

**Implementation.**

- Config: `ImagePrefs.pills: Vec<String>` in `src/prefs.rs` (`[images]`, next to
  `reserved_properties`; `#[serde(default)]`, default empty). Document in `moonlight.conf.example`,
  `moonlight.conf` and `CONFIGURATION.md`. Validation: drop blanks and duplicates (no start-up
  warning, see the progress note). Pills show only custom properties; a core field such as
  `disk_format` is not a metadata key (said in the docs).
- Images list (`src/pages/lists.rs`, the *Name* column of `ImagesPage`, line ~196):
  `Image.properties` already holds every custom property, so the client only needs the keys:
  the page reads `[images] pills` from the prefs context (see how `reserved_properties` or
  `allow_location` reach the UI) and renders the name link plus a `ImagePills` widget below it
  (a `div` with the pills; nothing when none match). Filter and sort stay on the name.
- Wizard (`src/model/choice.rs`, `src/server/mapping/choices.rs`): `image_choices` builds the
  rows from raw Glance JSON and has no prefs, so add a `#[serde(default)] pub tags:
  Vec<(String, String)>` to `Choice` (key, value; only present keys, in config order) filled by
  `image_choices(raw, snapshots, pills)` from the same list (its callers pass
  `prefs.images.pills`). Render it in the pick table's name cell (`src/components/pick.rs`) with
  the same widget. The pick table's filter may match the pill values too (decide when building;
  cheap: append them to the searched text).
- Widget: `widgets::ImagePills { pills: Vec<(String, String)> }` in `src/components/widgets.rs`
  next to `AzPill`: a neutral outline pill (not a per-value colour; AZ colours mean zones),
  `title` = the metadata name (`os_patch_date`), as asked; long values are truncated with an
  ellipsis, and then the `title` becomes `key: value` so the full value stays reachable. CSS
  `.image-pill` in `style/main.css` (small, muted, in a wrapping flex row, dark theme through
  `light-dark`).
- Tests: a pure `fn image_pills(properties, keys) -> Vec<(String, String)>` in the model (config
  order, absent keys skipped, empty keys list gives none, non-string values as the mapping
  already renders them) used by both places; `image_choices` test with two images, one lacking a
  key; `ImagePrefs` default and parse test, plus the start-up warning. Browser check, dry-run
  only: Compute › Images and the wizard's *Source* step, with an image with both, one and none of
  the properties; hover shows the key; phone width wraps; dark theme.
- Open questions: whether the value or the key labels the pill (decided here: the value, with
  the key on hover, as asked); the wizard's filter matching pill values.

## 131. Glance image sharing: share, accept or reject, unshare

> 🔗 **Issue:** [#20]

**Goal.** Glance lets a project share a `visibility = shared` image with other projects
(*members*). Moonlight only lists the images shared with the project that already accepted them;
there is no way to share an image, to see who it is shared with, to take back the share, or to
accept an image another project offered (Glance hides a `pending` share from the list). Horizon
has no UI for any of this (`openstack image add project|set --accept` only), so this goes beyond
Horizon parity. What the user gets:

- *Share Image* (row menu and detail header, owner only, image `visibility = shared`): a dialog
  asking for the project ID to share with (typed by hand), sent as a new member in state
  `pending`.
- A *Shared with* card in the image detail (owner: every member with its status `pending`,
  `accepted` or `rejected`, and an *Unshare* action per row; a member project: its own status).
- *Unshare* (the row's action, and *Stop sharing* in the confirmation): removes the member.
- *Accept* / *Reject* for the receiving project: in the Images list a banner (*N images shared
  with this project are waiting*) lists the pending offers; each row has
  *Accept* and *Reject* (and, once accepted, *Stop using*, which sets it back to `rejected` so
  the image leaves the list).

**Implementation.**

- SDK (`openstack-sdk-image` 0.22.8) has `image::v2::image::member::{list, create, get, set,
  delete}`: `GET/POST /images/{id}/members`, `GET/PUT/DELETE /images/{id}/members/{member_id}`.
  `create` takes `member` (the project ID); `set` takes `status` (`accepted`, `rejected`,
  `pending`) and only the member itself may change it; `delete` is the owner's *Unshare*.
- Read: `fetch::image_members(os, id)` (new, `src/server/fetch.rs`, next to `image_detail`,
  line ~2083), mapped by a new `ImageMember { member_id, status, created_at, updated_at,
  project_name }` in `src/model/compute.rs` (names resolved through `project_names` like the
  owner). `ImageDetail` (`src/model/detail.rs`) gets `members: Vec<ImageMember>`, fetched only
  when the image is `shared` (a second call that a private or public image never makes), soft
  failure like the other optional lookups (to check against the test cloud: what Glance returns
  to a non-owner listing the members of an image shared with them, probably only their own row
  or a 403; show what it gives).
- Pending offers: Glance's `GET /images` returns only accepted shares by default; the pending
  ones need `visibility=shared&member_status=pending` (the `member_status` builder is already
  used by `launch_images_raw`, `src/server/fetch.rs` line ~344). Add a `PagedList::Images`
  variant filter, or a small separate fetch `pending_images(os)` for the banner count and the
  banner; decide which when building (the list is paged by `limit`/`marker`).
- Writes, always through `OsAction` (`src/model/action.rs`, `src/server/actions/image.rs`):
  `ImageShare { id, project_id }` (POST member), `ImageUnshare { id, project_id }` (DELETE),
  `ImageMemberStatus { id, status }` (PUT `status` for the token's own project; `accepted` or
  `rejected`). Each has a dry-run test asserting method, path and body
  (`POST /images/i/members {"member":"p"}`, `PUT /images/i/members/<own project> {"status":
  "accepted"}`), validation (project ID not empty, not the owner's own project, status in the
  allowed set), and `ActionOutcome` text in both languages. Gated by `[writes] mode = on` like
  every write; no capability gate (Glance image API v2 always has members), but hide *Share*
  unless the image is `shared` and owned by the project, and offer to switch a private image
  to `shared` first (a note in the dialog, not an automatic change).
- UI: dialogs in `src/components/ops/images.rs` (`image_owner_items` for *Share Image*, a
  `Dialog::confirm` for *Unshare*), a *Shared with* `Card` in `ImageDetailPage`
  (`src/pages/details.rs`, line ~765) with a table in the style of the other detail cards, the
  pending banner in `src/pages/lists.rs` (`ImagesPage`). New `K::` keys in `src/i18n.rs`, both
  languages.
- Tests: mapper test for the member list (statuses, names, missing name); dry-run tests above;
  `image_items` test that *Share Image* shows only for an owned `shared` image; browser check,
  dry-run only: the dialogs open, the card shows on a shared image, nothing submitted.
- Decided (user, 2026-11-18): the target project is typed by hand, as a project ID: no picker and
  no project list (so the dialog needs no `GET /projects`, and works for any user). The pending
  offers show in a banner on the Images list (with the count and the *Accept* / *Reject* rows),
  not elsewhere. Admin › Images gets the same *Shared with* card and actions, since Glance lets
  an admin read and edit any image's members (slice 4). What Glance returns to a non-owner
  listing an image's members is checked on the dev cloud (the test cloud), where the whole
  feature is tested, dry-run first.
- Slices: (1) read-only *Shared with* card and the pending count; (2) *Share* and *Unshare*;
  (3) *Accept* / *Reject* and the pending banner; (4) the same card and actions in Admin ›
  Images.

## 132. 🐞 FIX: Volume-backed instance snapshots are not recognised as *Instance Snapshot*

> 🔗 **Issue:** [#21]
>
> ✅ **Done.** (2026-11-20) `is_instance_snapshot` in `src/server/mapping/image.rs`:
> `image_type == "snapshot"`, or a `block_device_mapping` (JSON string or array) with an entry
> `boot_index 0`, `source_type snapshot`, `destination_type volume`; malformed mappings are not
> snapshots. Used by `images_page` (`Image.is_snapshot`, so Compute and Admin lists and the
> detail *Type*) and `image_choices` (the *Instance Snapshot* / *Image* split). Tests: the
> predicate (ephemeral, volume-backed, image-sourced BDM, non-boot entry, array form, malformed,
> plain) and the split in `launch_images_split_snapshots_and_carry_sizing_facts`. Browser: the
> test cloud's `whismur-snapshot-1` shows *Snapshot* in Compute › Images. Not checked: Horizon's
> own rule (copied the BDM rule above, not read from its source) and the wizard's *Source* step
> in the browser. Launching an instance snapshot already goes through `imageRef` (the `Image`
> boot source), so the request needs no change.

**Goal.** A snapshot taken of a volume-backed instance must show as an *Instance Snapshot*:
*Type* column of Compute › Images (and the detail page's *Type*, Admin › Images), and the
*Instance Snapshot* list in the *Launch Instance* › *Source* step (it must also leave the plain
*Image* list). Reported by the user (2026-11-20) on the test cloud's `whismur-snapshot-1` and
`whismur-snapshot-2`: Horizon, opened side by side, did tell them apart, Moonlight showed plain
images in both places.

**What the data shows** (read-only `GET` of Horizon's `/dashboard/api/glance/images/`, the
two images): Nova's volume-backed snapshot has **no `image_type` property**. It has
`size: 0`, `disk_format: raw`, `base_image_ref: ""`, `root_device_name`, `bdm_v2: "True"`
and a `block_device_mapping` string (JSON list) whose root entry is `source_type: snapshot`,
`destination_type: volume`, `boot_index: 0`, `snapshot_id: <Cinder snapshot>`,
`volume_size: 20`. It also copies the source image's properties (`os_distro`, `os_version`,
`owner_specified.*`…) and `owner_user_name` / `owner_project_name`. Instance snapshots of an
ephemeral instance do carry `image_type=snapshot` (that is what works today).

**Implementation.**

- One pure predicate `is_instance_snapshot(im: &Value) -> bool` in `src/server/mapping`
  (shared by `image.rs` and `choices.rs`, tests next to it): `image_type == "snapshot"`, or a
  `block_device_mapping` that parses (string or array) to an entry with `boot_index == 0`,
  `source_type == "snapshot"`, `destination_type == "volume"`. Use it in `images_page`
  (`is_snapshot`, `src/server/mapping/image.rs:35`) and in `image_choices`
  (`src/server/mapping/choices.rs:39`, the `snapshots` split), and check any other
  `image_type` reader (`rg 'image_type' src`; the Admin › Images list uses the same
  `Image.is_snapshot`).
- Open question to settle first: what Horizon keys on (its launch wizard and image table), so
  Moonlight matches it. Read the open Horizon wizard's *Source* step (read-only) or Horizon's
  source for `image_type` / `block_device_mapping`; if Horizon needs more than the BDM
  (e.g. `base_image_ref` empty), copy its rule, not the guess above. A user-made image with a
  BDM that boots from a snapshot (rare) would also match; accept it if Horizon does the same.
- Launching from such a snapshot: check that *Launch Instance* with `source=instance_snapshot`
  builds the right request for an image with `size: 0` and a BDM (Nova boots it by `imageRef`;
  `min_disk`/*Create New Volume* defaults must not break). The CLI equivalent (item 129,
  `src/model/cli.rs`) uses the same `source`.
- Tests: mapper tests with both fixtures (ephemeral `image_type=snapshot`, volume-backed BDM
  without `image_type`, plain image with a BDM of `source_type: image`, malformed BDM string);
  `image_choices` split test. Browser check (dry-run, dialog opened and cancelled): Images list
  *Type*, the wizard's *Instance Snapshot* source on the test cloud's two snapshots.

## 133. Images list: all rows the same height, with or without pills

> ✅ **Done.** (2026-11-20) `ImagePills` takes `reserve: bool`: with no pills it renders an empty
> `div.image-pills.image-pills-reserved` (`min-height` of one pill, 18.5 px) instead of nothing.
> Compute › Images passes `reserve = !prefs_tracked().images.pills.is_empty()`, so with
> `pills = []` rows stay compact. Admin › Images has no pills; the *Launch Instance* pick table
> (`pick.rs`) is untouched (same raggedness; ask the user if they want it). Test:
> `image_pills_reserve_a_line_only_when_asked`. Browser (test cloud, `pills` set): 25 rows, all
> 62.8 px, except the last (62.3: it has no bottom border; cell content heights are identical).
> Not checked: `pills = []` live (config is the user's), phone width, dark theme.

**Goal.** In Compute › Images (and Admin › Images if it shares the column), an image with
metadata pills (item 130) makes its row taller than one without, so the list looks ragged. Every
row gets the taller height, the one of a row with a line of pills, whatever the image's
properties are. The user asked for the "big" height (2026-11-20). Only when `[images] pills` is
configured: with no keys there are no pills and the rows stay as compact as today.

**Implementation.**

- The name cell is built in `src/pages/lists.rs` (`ImagesPage`, *Name* column): the link, then
  `widgets::ImagePills` (`src/components/widgets.rs:411`), which renders `div.image-pills`
  (`style/main.css:814`, `margin-top: 3px`, pills `line-height: 1.5`, 11px) and, I assume,
  nothing when the list is empty. Check first whether it renders nothing or an empty div.
- Preferred fix, CSS only: when the page has pills configured, reserve the line even for an image
  without any: render the `div.image-pills` always (empty) with a `min-height` of one pill
  (`calc(11px * 1.5 + 2px)` plus the margin), or give the cell a `min-height`. The widget must
  know whether pills are configured at all (the prefs context, as item 130 does), so a
  deployment with `pills = []` keeps today's compact rows. Alternative: a `.has-pills` class on
  the table when the loaded rows include any pill, so only lists that show pills pay the height.
- Do not touch the pick table of *Launch Instance* (`src/components/pick.rs:218`) unless the
  user wants the same there: ask when building (it has the same raggedness).
- Tests: a widget or model test that the reserved line is there for an empty pill list when pills
  are configured and absent when not. Browser check (dry-run): Images list on the test cloud
  with `pills` set; measure `getBoundingClientRect().height` of every row (all equal) and of a
  list with `pills = []` (unchanged); phone width and dark theme.

## 134. Instances list: the *from volume* tag always on the line under the image name

> ✅ **Done.** (2026-11-20) `from_volume_cell(name, l, stacked)` in `src/pages/instances.rs`
> renders the name and the tag; `image_cell` and `late_image_cell` use it. Lists (Compute and
> Admin › Instances) pass `stacked = true`, which adds the class `from-volume`
> (`.tag.from-volume { display: table; margin-top: 2px }` in `style/main.css`); the detail
> page passes `false` and keeps the tag beside the name (the open question, settled as lists
> only). Test: `from_volume_tag_is_stacked_only_in_lists`. Browser (test cloud): 6 rows, 6 tags,
> `display: table`, every tag below its name. Not checked: narrow window, dark theme, Admin list,
> and whether the taller boot-from-volume rows look ragged next to image-booted ones.

**Goal.** In Compute › Instances, the *Image* column shows a boot-from-volume instance's image
name followed by a `from volume` tag; the tag sits beside the name when both fit the column and
drops under it when they do not, so rows look uneven. The tag goes on the next line always, even
when it would fit beside the name (requested 2026-11-20). Rows of instances booted from an image
stay one line; the instance list should keep working with the tag in the same position for every
boot-from-volume row.

**Implementation.**

- The cell is `image_cell` in `src/pages/instances.rs:86` (`<span>{name}</span>" "<span
  class="tag" …>`), and the same markup is repeated in `late_image_cell` (`:112`, paged lists,
  Admin › Instances via `src/pages/admin.rs:307`). Make the tag a block: wrap both in one
  helper (`from_volume_cell(name, l)`) that renders the name and
  `<span class="tag from-volume">` with `display: table` (or `display: block; width:
  fit-content`) and a small `margin-top`, so the tag is never inline with the name. Add the rule
  next to `.tag` (`style/main.css:290`), colours as tokens only.
- Open question: `image_cell` is also used by the instance detail page's *Image* row
  (`src/pages/instance_detail.rs:302`), where one line is probably better. Ask the user, or
  give `image_cell` a `stacked: bool` and pass `true` from the lists only (default
  assumption: lists only, as the request says *Instances View*).
- Table rows with a stacked tag are taller than image-booted ones; if that looks ragged, see
  item 133 for the pattern (reserve the line), but do not add it unasked.
- Tests: the helper's HTML contains the tag in its own block (as `image_pills_reserve_a_line_
  only_when_asked` in `src/components/widgets.rs` does). Browser check (dry-run): Instances list
  with boot-from-volume and image-booted rows, a wide and a narrow window, dark theme, and the
  Admin list.

## 135. FIX: *Launch Instance* with a server group fails

> 🚧 **In progress.** Fixed in code, not yet launched for real. Cause (from the SDK source and
> Nova's schema, not from the cloud's error text): `create_219::OsSchedulerHints.group` is a
> `Vec`, so the body carried `"group": ["<id>"]`, while Nova takes one UUID string. New
> `Reshaped<E>` / `reshaped(endpoint, fix)` in `src/server/actions/mod.rs`: a `RestEndpoint`
> that delegates everything (path, microversion, response key, headers) to the typed endpoint
> and passes only the body through a function; `server_create` uses it with
> `group_hint_as_string` (`src/server/actions/compute.rs`), so the preview shows what is sent.
> The launch test asserts `"group": "g1"`. 663 of 663 tests pass, both clippy variants clean.
> **Left:** a real launch with a server group on the test cloud (creates an instance: needs the
> user's go-ahead), confirm it is listed on the group's detail page, delete it.

**Goal.** Launching an instance with a server group chosen in the *Server Groups* step must
work. Today the request is rejected ("OpenStack rejected the request"); without a server group
it succeeds.

**Implementation.**

- Suspect: `server_create` in `src/server/actions/compute.rs` (~line 129) sends the scheduler
  hint as a list, `os:scheduler_hints.group = ["<id>"]` (`OsSchedulerHintsBuilder::group(vec![…])`),
  and its test asserts that list (~line 819). Nova's `os:scheduler_hints` schema takes `group` as
  a single UUID string (a list is valid only for hints such as `different_host`), so a 400 is
  expected. Check the SDK's `OsSchedulerHints` type: if `group` is `Vec`, serialise it as a
  string (a custom `Serialize` on a `serde_json::Value` hint, or the SDK's own field if there is
  a single-valued variant) rather than guessing.
- Reproduce first, in dry-run: read the preview body in the result dialog (`[ui] show_requests`)
  and compare with the Nova API reference. If the body is right, read the real 400 message
  (the dialog's error detail) before changing anything: other causes are a server group on a
  policy the scheduler cannot satisfy or the microversion (`group` hint needs none).
- Test: update the dry-run test to assert the corrected body; add the exact error text to the
  note once seen. Real check only on the test cloud, with the user's go-ahead (it creates an
  instance): launch with a group, confirm it appears as a member on the group's detail page,
  delete it.

## 136. Router detail › *Interfaces*: select several and delete them at once

> ✅ **Done.** `interface_bulk_key` and the `Select` in `router_interfaces`
> (`src/pages/details.rs`): a checkbox per row and a header checkbox; the gateway port
> (`network:router_gateway`) has none; *Delete Interfaces (n)* (`K::DeleteInterfaces`, both
> languages) opens `ops::bulk_delete`, which now takes any `Fn(String) -> OsAction` so it can
> capture the router's ID: one `RouterRemoveInterface` per port in a `Batch`, labelled by fixed
> IPs. Test `the_gateway_port_is_not_selectable_for_bulk_interface_delete`. Browser (test
> cloud, writes on, a dummy router and two throwaway networks created and removed with the
> user's go-ahead): two interfaces selected, the dialog lists both, submitting sent two
> `PUT …/remove_router_interface` with their `port_id`, the table emptied, and the *Command
> Line equivalent* is there. The row menu is unchanged. Not checked: phone width, dark theme.

**Goal.** Like Horizon's *Interfaces* tab: a checkbox per row, a select-all header and a
*Delete Interfaces* button that removes the ticked interfaces after one confirmation. Today
only the row menu's *Delete Interface* exists (`ops::interface_items`).

**Implementation.**

- The table is in `src/pages/details.rs` (~line 510, `ops::interface_items`). Give it a
  `Select { key, picked }` as the lists do (`src/pages/lists.rs:64`), with a bulk button next
  to the table built with `ops::bulk` (AGENTS.md §7: danger dialog listing the interfaces as
  bullets, "Yes, I understand"), one `OsAction::RouterRemoveInterface { id, port_id }` per
  interface in a `Batch`.
- The gateway port (`network:router_gateway`) offers no delete, so it is not selectable (the
  rule of `only_owned_networks_are_selectable_for_bulk_delete`, `lists.rs:1266`); a test
  for it. Keep the row menu.
- Browser check, dry-run: select two, open the dialog, see one request per interface.

## 137. Network detail › *Subnets*: select several and delete them at once

> ✅ **Done.** `subnet_bulk_key`, `subnet_search` and the `Select` in `network_subnets`
> (`src/pages/details.rs`), only when the project owns the network (another's subnets stay
> read-only, with no checkbox column): *Delete Subnets (n)* (`K::DeleteSubnets`) with one
> `SubnetDelete` per subnet in a `Batch`. Test `subnets_are_selected_by_id_and_labelled_by_name`.
> Browser (test cloud): on a network of another project the tab is read-only; on an owned one,
> two of three subnets selected and deleted, two `DELETE /subnets/{id}`, one left. A stale
> browser bundle first hid the button: reload without cache after a rebuild.

**Goal.** As item 136, for the *Subnets* tab of a network: checkboxes, select-all and a
*Delete Subnets* button; the ticked subnets are deleted after one confirmation, like Horizon.

**Implementation.**

- `network_subnets` / `subnet_columns(owned)` in `src/pages/details.rs` (~lines 245-281): add
  a `Select` and the bulk button (`ops::bulk`, one `OsAction::SubnetDelete { id }` per subnet
  in a `Batch`; the CLI equivalent already joins them into one `openstack subnet delete`).
- Only when the network is the project's (`owned`): another's subnets are read-only, so no
  checkboxes there. Also check whether a subnets list outside the network detail exists
  (Horizon has none) before adding more.
- Test the selectable rule next to the page's other tests; browser check in dry-run: two
  subnets, the dialog lists both, the preview shows two `DELETE /subnets/{id}`.

## 138. *Add Interface* with an optional *IP Address* (a second router on the same subnet)

> ✅ **Done.** Built: `OsAction::RouterAddInterface` has `ip_address` and `network_id`
> (both `#[serde(default)]`); `router_add_interface` (`src/server/actions/router.rs`) without an
> IP is the old single `PUT`, with one it validates the address, creates the port
> (`POST /ports`, `fixed_ips: [{subnet_id, ip_address}]` on `network_id`) and adds it by
> `port_id`, deleting the port again if the `PUT` fails. The dialog
> (`ops::add_interface_dialog`) has an optional *IP Address* (`K::InterfaceIpHelp`,
> `K::TipInterfaceIp`) and a hidden fixed `network` field that `on_change` fills from the first
> cell of the picked subnet's choice (`mapping::subnet_choices`, which now puts the network ID
> there; only submitted fields reach the action, hence the field). CLI equivalent: `PORT_ID=$(openstack
> port create --network … --fixed-ip subnet=…,ip-address=… '' -f value -c id)` then `router
> add port`. Tests: the two dry-run shapes, the invalid address and the missing network, the CLI
> chain, `subnet_choices`; 664 of 664 pass, both clippy variants and `cargo doc` clean. Browser
> (test cloud, writes on, dummy routers and a network created and removed): router A on a subnet,
> router B without an IP got the 409 (generic text), with `10.251.1.9` the dialog sent the
> `POST /ports` and the `PUT` and B listed the interface. Horizon's dialog was read on 2026-11-24
> (read-only, form URL by GET): *Subnet* (required) and *IP Address (optional)*, whose text says
> that blank uses the subnet's gateway IP and, if that is in use, another address of the subnet
> must be given. Same as Moonlight.
> 2026-11-24: the 409 has a readable message: `router_add_interface` rewords the error detail
> (`in_use`, `src/server/actions/router.rs`) to "the subnet's gateway IP is already used by
> another router: enter an IP Address" (no IP) or "the IP address is already in use in this
> subnet" (with one), only for HTTP 409, kind kept. It is applied after `errors::public`, so it
> shows with `[ui] show_error_details` on or off. Unit test only: the 409 was not provoked
> again in the browser. Browser (dialog opened, not submitted): at 375 px the dialog is 343 px
> wide with no horizontal overflow, and in the dark theme (`data-theme=dark`) the dialog, input
> and footnote are legible. 665 of 665 tests pass, both clippy variants clean.

**Goal.** Neutron allows several routers on one network or subnet, as long as their interfaces
have different IPs. *Add Interface* in Moonlight takes only the subnet, so the interface gets
the subnet's gateway IP; when another router already has it, Neutron answers 409 and the
dialog says only "OpenStack rejected the request" (seen on the test cloud, 2026-11-23). Horizon
has an optional *IP Address* field in its *Add Interface* dialog (from memory; read it in the
production Horizon, read-only, before building, §1.4): blank means the gateway IP, filled
means that fixed IP. Moonlight gets the same field.

**Implementation.**

- `OsAction::RouterAddInterface` (`src/model/action.rs`) gains `#[serde(default)] ip_address:
  Option<String>`; `add_interface_dialog` (`src/components/ops/routers.rs:38`, opened from
  the router menu and the Interfaces tab in `src/pages/details.rs`) gets an optional text
  field `ip` with a one-line footnote and an (i) tip (blank = the subnet's gateway IP; the IP
  must be inside the subnet's CIDR and free).
- `router_add_interface` (`src/server/actions/router.rs:133`): without an IP, as today. With
  one, Horizon's way: `POST /ports` on the subnet's network with `fixed_ips:
  [{subnet_id, ip_address}]` (`x.create`, which returns a placeholder ID in dry-run), then
  `PUT add_router_interface` with `port_id`. The subnet's network ID is needed: look the
  subnet up with a GET (as `fetch.rs`) or carry it in the choice; prefer carrying it
  (`ChoiceSet::Subnets` cells) over an extra request. If the second call fails, the port is
  left behind: delete it (`OsAction`-free, through `Exec`) and say so in the error.
- Validate the address (`std::net::IpAddr`) before sending; `AppError::invalid` otherwise.
- CLI equivalent (`src/model/cli.rs`, item 129): with an IP, `openstack port create --network
  … --fixed-ip subnet=…,ip-address=…` capturing `PORT_ID`, then `openstack router add port
  <router> "$PORT_ID"`; without one, the existing `router add subnet`.
- Better error: map the 409's detail (`IpAddressInUse`, `RouterInterfaceInUseByFloatingIP`…)
  to a readable message if `server::errors::classify` can see it; check how the 409 reaches
  the dialog (it showed only the generic text).
- Tests: dry-run for both shapes (exact bodies of the port and of the interface request), the
  invalid address, the CLI chain. Browser check on the test cloud (writes on): a dummy router
  with an interface on a subnet that already has one, without IP (409 expected, readable
  message), then with a free IP (works); delete the dummies afterwards.

## 139. *Associate Floating IP* on a load balancer, as Horizon

> 🔗 **Issue:** [#22], [#24] (from Network › Floating IPs), [#25] (from the load balancer row)
>
> ✅ **Done.** `LoadBalancerRow` (`src/model/lb.rs`) carries `vip_port_id`, `floating_ip` and
> `floating_ip_id`; `fetch::load_balancers` also lists the project's floating IPs (one more GET in
> parallel, `soft`), and `mapping::load_balancer_row` matches them by VIP port (the detail reuses
> it). `load_balancer_menu` (`src/components/ops/octavia.rs`) gives the row and the header the
> same *Associate* / *Disassociate Floating IP*; the dialog is `associate_ip_to_port_dialog`
> (`src/components/ops/instances.rs`), sharing `associate_ip_fields` / `associate_ip_action` with
> the instance's: *Allocate a new IP from a pool* or a free IP. The list's *IP Address* shows
> the floating IP under the VIP, and its search finds it. Floating IPs › *Associate*:
> `ChoiceSet::AssociablePorts` now goes through `mapping::associable_port_choices`, which adds
> the VIP ports (`device_owner` `Octavia`) labelled by load balancer name (`lb_vip_names`, from
> the Octavia list, only with the plugin; port name otherwise); the admin
> `AllAssociablePorts` too. An instance's own dialog never lists them (their `device_id` is not
> the server). Tests: `the_row_menu_offers_associate_or_disassociate_by_the_vip_floating_ip`,
> `associate_ip_to_a_known_port_has_no_port_field`, `load_balancer_list_rows`,
> `load_balancer_vips_can_take_a_floating_ip_but_are_no_instance_port`. Browser (test cloud,
> writes on, 2026-11-26, a throwaway load balancer): the row offered *Associate*, allocating
> from a pool sent one `POST /floatingips` with the VIP `port_id`, the list showed both
> addresses and switched to *Disassociate*; disassociated from the detail header (`PUT`,
> `port_id: null`); the free IP's *Associate* listed the load balancer by name; IP released and
> load balancer deleted. The project also has a VIP port whose load balancer is gone
> (`octavia-lb-9a72a052…`): it is offered under its port name; left alone.

**Goal.** In Horizon, a load balancer's row menu has *Associate Floating IP*, whose dialog picks
an existing free IP or allocates one from a pool and attaches it to the VIP port. In Moonlight
it cannot be done from the list, and the detail page's dialog only lists the free floating IPs
already allocated to the project, so a project with none cannot give a load balancer a public
address without leaving the page. Same behaviour as the instance's dialog: both ways, from the
list row and from the detail header.

**Implementation.**

- Today: `load_balancer_menu` (`src/components/ops/octavia.rs`) adds *Associate* / *Disassociate
  Floating IP* only when it gets the `LoadBalancerDetail` (detail header); the row menu
  (`load_balancer_items`, used by `src/pages/lists.rs`) passes `None`, so the list has neither.
  The association dialog is a single `Field::select` over `ChoiceSet::FreeFloatingIps` and sends
  `OsAction::FloatingIpAssociate { id, port_id: vip_port_id }`.
- `LoadBalancerRow` (`src/model/lb.rs`) lacks the VIP port and the floating IP, which only
  `LoadBalancerDetail` has (`server/mapping/octavia.rs`: matched from `x.floating_ips` by
  `port_id`). Add `vip_port_id` (a `load_balancer_row` field, `vip_port_id` is in the Octavia
  list) and the floating IP `(id, address)` to the row; the list fetcher in `server/fetch.rs`
  then needs the project's floating IPs (one extra GET, only with Octavia and `router`).
  Open question: show the floating IP as a column in the list, as Horizon does.
- Dialog: reuse the shape of `ops::associate_ip_dialog` (`src/components/ops/instances.rs:544`,
  *Allocate new IP* check, *Pool* select, existing-IP select, `OsAction::FloatingIpAllocate
  { port_id: Some(vip_port) }` or `FloatingIpAssociate`); extract a helper taking a fixed port
  instead of the port select. Gate as the instance's (needs the Neutron `router` extension).
- Disassociate stays as is (`FloatingIpDisassociate`), now also on the row.
- From the floating IP's side ([#24], 2026-11-25): Network › Floating IPs › *Associate*
  (`floating_ip_items`, `src/components/ops/floating_ips.rs:206`) offers only instance ports,
  because `ChoiceSet::AssociablePorts` (`src/server/fetch.rs:4572`) goes through
  `mapping::instance_port_choices` (`src/server/mapping/choices.rs`), which keeps only
  `device_owner` `compute:*`. Horizon also lists the load balancers' VIP ports there (device
  owner `Octavia`), labelled by the load balancer's name and VIP address. Add those ports
  (only for the floating IP dialog, not `InstancePorts`; same `without_fip` and
  `fip_topology_check` filters), labelled from the Octavia list when it is available. Same
  for the admin panel's `AllAssociablePorts` if cheap. Test the mapping with a VIP port.
- CLI equivalent (item 129, `src/model/cli.rs`): `FloatingIpAllocate` with a port already has
  one; check it covers the load balancer case.
- Tests: the dialog builds both actions (as `associate_ip_picks_an_existing_ip_or_allocates_one`),
  the row mapping carries the port and the IP, the dry-run shapes already exist. Browser check
  on the test cloud (writes on): create a throwaway load balancer, associate by allocating,
  disassociate, delete it and the IP.

## 140. *Create Port* to Horizon parity: port security, MAC address, VNIC type, device ID and owner

> 🔗 **Issue:** [#23], [#26] (same request from a tester: port security off and several
> security groups at creation)
>
> ✅ **Done.** `OsAction::PortCreate` gained `subnet_id`, `mac_address`, `device_id`,
> `device_owner`, `vnic_type`, `port_security` and `security_group_ids` (all
> `#[serde(default)]`, `None` = not sent). `port_create` (`src/server/actions/network.rs`) sets
> each only when present, checks the MAC with `unicast_mac` (six hex pairs with `:` or `-`,
> lower-cased; multicast refused) and drops the groups when port security is off (Neutron
> refuses them). `create_port_dialog` (`src/components/ops/networks.rs`) is a two-step wizard
> as *Edit Port*: *Info* (name, admin state, device ID and owner, MAC, *Subnet* (the network's
> own, `Source::Of(Subnets, network)`), fixed IP, VNIC type with `binding`, port security with
> `port-security`), then *Security Groups*, open while port security is on; none picked =
> Neutron's `default` group. The field builders are shared with `edit_port_dialog`
> (`vnic_type_field`, `port_security_field`, `port_groups_field`, `port_groups_on`). Horizon's
> *Specify subnet* mode is the optional *Subnet* (with or without a fixed IP); *Binding host*
> left out. CLI: `--fixed-ip subnet=…,ip-address=…`, `--mac-address`, `--device`,
> `--device-owner`, `--vnic-type`, `--enable-/--disable-port-security`, `--security-group`.
> Tests: `port_create_sends_only_the_fields_given`, `port_create_refuses_a_bad_or_multicast_mac`,
> `create_port_sends_only_what_was_filled`, the CLI line. The gating (no `binding` /
> `port-security`) is not unit-tested: `caps()` needs the dialog context. Browser (test cloud,
> writes on, a throwaway network): a port with MAC `FA:16:3E:77:00:01`, a fixed IP and port
> security off (sent lower-cased, read back on its detail page, no security group), a port
> with only a subnet and two groups; a multicast MAC got "a multicast MAC address can't be a
> port's" without a request. Both ports and the network deleted.

**Goal.** Horizon's *Create Port* (Network › Networks › network › Ports) takes the name, admin
state, device ID, device owner, MAC address, a fixed IP or subnet, the VNIC type, port security
and, with port security on, the security groups. Moonlight's dialog has only name, admin state and
one optional fixed IP, so a port with a chosen MAC, a `direct` VNIC (SR-IOV) or port security off
(needed for appliances, NAT or VRRP) cannot be created without the CLI. Moonlight gets the same
fields, with the same defaults as Horizon (VNIC *Normal*, port security on).

**Implementation.**

- `OsAction::PortCreate` (`src/model/action.rs:349`) gains `#[serde(default)]` fields:
  `mac_address`, `device_id`, `device_owner` (`Option<String>`), `vnic_type: Option<String>`,
  `port_security: Option<bool>` and `security_group_ids: Option<Vec<String>>` (`None` = not
  sent, so the cloud's defaults apply, as in `PortUpdate`).
- `port_create` (`src/server/actions/network.rs:361`): the SDK's `port::create::PortBuilder` has
  `mac_address`, `device_id`, `device_owner`, `binding_vnic_type` (the enum `PortUpdate` already
  maps by its serde names), `port_security_enabled` and `security_groups`; set each only when
  present. Validate the MAC (six hex pairs, `:` separated) and reject a multicast one
  (`AppError::invalid`) before sending; `device_owner` free text, trimmed.
- `create_port_dialog` (`src/components/ops/networks.rs:549`): add the fields in Horizon's order,
  after *Fixed IP*. Reuse `VNIC_TYPES` and the gating of `edit_port_dialog`
  (`src/components/ops/instances.rs:750`; extract the shared field builders): VNIC type only with
  `needs::PORT_BINDING`, port security only with `needs::PORT_SECURITY`. Security groups as the
  second step of the edit dialog (`ChoiceSet::SecurityGroupIds`, `enabled_if` port security),
  turning the dialog into a two-step form like *Edit Port*. Footnotes and (i) tips in EN and ES
  (`K::TipVnicType` and `K::TipPortSecurity` exist). Open questions: Horizon's *Binding host*
  (admin only, hidden by default: leave out) and *Specify subnet*, which is a different
  fixed-IP mode (`fixed_ips: [{subnet_id}]`): do it if cheap, else a follow-up.
- Make sure no other caller breaks: `PortCreate` is also built in `src/server/actions/router.rs`
  (item 138 tests) and the CLI mapping `src/model/cli.rs:540`.
- CLI equivalent (item 129): add `--mac-address`, `--device`, `--device-owner`, `--vnic-type`,
  `--enable-port-security` / `--disable-port-security` and one `--security-group` per group to
  `openstack port create`.
- Tests: dry-run with every field and with none (exact bodies, `binding:vnic_type`,
  `port_security_enabled`), the invalid and the multicast MAC, the dialog gating when the cloud
  lacks `binding` or `port-security`, the CLI line. Browser check on the test cloud (writes on):
  a port with a MAC and port security off, read it back in the port's detail, delete it.

## 141. Network detail › *Ports*: select several and delete them at once

> 🔗 **Issue:** [#27]
>
> ✅ **Done.** `port_bulk_key` and a `Select` in `network_ports` (`src/pages/details.rs`), only
> on the project's own networks; *Delete Ports (n)* (`K::DeletePorts`) sends one `PortDelete`
> per port in a `Batch` (the CLI equivalent is one `openstack port delete` with every ID).
> `ops::port_deletable` decides for the checkbox and the row menu alike: ports owned by
> `network:*` (router interfaces and gateway, DHCP, `network:distributed`) and `Octavia` (a
> VIP) have neither, as Horizon hides *Delete Port* for `network:*`. Test
> `only_ports_with_a_delete_are_selectable_for_bulk_port_delete`. Browser (test cloud, writes on,
> 2026-11-26): on a throwaway network the `network:distributed` port's checkbox is disabled and
> its menu has only *Edit Port*; two ports ticked, the dialog listed both, two
> `DELETE /ports/{id}`, one port left; the network was then deleted.

**Goal.** As items 136 and 137, for the *Ports* tab of a network: a checkbox per row, a
select-all header and a *Delete Ports* button that deletes the ticked ports after one
confirmation, like Horizon's. Today only the row menu's *Delete Port* exists
(`ops::port_items`, `src/components/ops/networks.rs:570`).

**Implementation.**

- `network_ports` / `port_columns` in `src/pages/details.rs` (~lines 312-354): add a `Select`
  with a `port_bulk_key` (label `port_label`, as `subnet_bulk_key` / `interface_bulk_key`) and
  the bulk button next to *Create Port*: `ops::bulk_delete(l, K::DeletePorts, items, |id|
  OsAction::PortDelete { id })` in a `Batch`. New `K::DeletePorts` in EN and ES.
- Which ports are selectable: Horizon lets every port be ticked, but deleting a router
  interface (`network:router_interface*`), the gateway (`network:router_gateway`), the DHCP
  port or an Octavia VIP through `DELETE /ports` fails or breaks the owner. Leave out the
  ports whose `device_owner` starts with `network:` or is `Octavia` (the row menu should match:
  check what `port_items` offers today), and the whole column when the network is not the
  project's (as item 137's `owned`). A test for the rule.
- CLI equivalent (item 129): check the `Batch` of `PortDelete` joins into one `openstack port
  delete`, as subnets do.
- Browser check on the test cloud (writes on): two throwaway ports on a dummy network, both
  selected, the dialog lists both, two `DELETE /ports/{id}`; delete the network afterwards.

## 142. Load balancer detail: select several resources and delete them at once

> 🔗 **Issue:** [#28]
>
> ✅ **Done.** Each tab of `src/pages/load_balancers.rs` (*Listeners*, *Pools*, *Members*,
> *Health Monitors*, *L7 Policies* and its rules) has a `Select` and a bulk button next to its
> create button (`tab_actions`), built with `ops::bulk_delete`: `K::DeleteListeners`,
> `DeletePools`, `DeleteMembers`, `DeleteHealthMonitors`, `DeleteL7Policies`, `DeleteL7Rules`.
> Members and rules are keyed `parent/id` (`pair_key` / `split_pair`) for `MemberDelete` and
> `L7RuleDelete`. The lock: `batch` (`src/server/actions/mod.rs`) resends an Octavia child
> delete answered 409 (`octavia_lock_retry`: after 1, 2, 3, then every 5 s, 14 retries, about
> a minute), dropping the refused request from the preview; other actions and other errors are
> not retried, nor are load balancer deletes. Tests
> `octavia_deletes_wait_out_the_load_balancer_lock`,
> `members_and_rules_carry_their_parent_in_the_selection_key`. Browser (test cloud, writes on,
> 2026-11-26, a throwaway load balancer with two listeners and two pools): both listeners in
> one go, then both pools in one go (0.56 s, two `DELETE`s each, all accepted). That cloud's
> Octavia took the second delete at once, so **the 409 retry was not exercised live**, only by
> the unit test. Members, monitors and L7 tabs were not tried in the browser (no members or
> policies on the test load balancer; the pools' deletion took the monitor with it).

**Goal.** Horizon's load balancer detail has checkboxes and a *Delete* button on its
*Listeners*, *Pools*, *Members*, *Health Monitors* and *L7 Policies* tables. Moonlight's tabs
(`src/pages/load_balancers.rs`: `listeners`, `pools`, `members`, `monitors`, `l7`) only have each
row's *Delete* in its menu. Add the same bulk delete to each tab, as items 136, 137 and 141.

**Implementation.**

- Each tab's `DataTable` gets a `Select` keyed by the resource's ID and labelled by name (or
  ID), and a bulk button next to its *Create* button (`create_button`), built with
  `ops::bulk_delete`: `ListenerDelete { id }`, `PoolDelete { id }`, `MemberDelete { pool_id,
  id }` (the key carries both: capture the pool in the closure or encode `pool_id/id`),
  `MonitorDelete { id }`, `L7PolicyDelete { id }`; L7 rules too if cheap
  (`L7RuleDelete { policy_id, id }`). New `K::Delete…` plural labels in EN and ES. Members
  span pools: one `Select` over the merged table.
- **Octavia locks the load balancer.** Every write leaves it in `PENDING_UPDATE` for a few
  seconds and Octavia answers 409 (*immutable*) to the next one, so `batch`
  (`src/server/actions/mod.rs:1183`, sequential, no wait) would fail all but the first
  delete. Before each item after the first, poll `GET /v2/lbaas/loadbalancers/{id}` until
  `provisioning_status` is `ACTIVE` (bounded, e.g. 60 s; skipped in dry-run), or retry the
  409 with backoff. Decide where it lives: an Octavia-aware step in `batch` keyed on
  `Plugin::LoadBalancer` actions, or a dedicated `OsAction::LbBatch { lb_id, items }`.
  Horizon does the same wait in its Angular delete service. Test the wait with the mock
  executor (two deletes, the second after an `ACTIVE` read).
- Deleting a pool removes its members and monitor; a listener with a default pool or L7
  policies may be refused: keep the per-item error in the result dialog (`ItemResult`).
- Browser check on the test cloud (writes on): a throwaway load balancer with two listeners
  and two pools, delete both of each at once, then the load balancer.

## 143. Mística branding, with a Cloud Portal layout

> ✅ **Done** (2026-12-03; the last round is at the end of these notes). Branch
> `mistica-branding`. Mockup: `new-branding/mockup/index.html`
> (static HTML; light and dark, collapsible sidebar, *Instances*, *Overview*, a dialog), approved
> with the changes under **Decisions**. Built so far:
>
> - `style/main.css`: `@font-face` for Telefonica Sans (`public/fonts/`, 300 to 700); the
>   `:root` tokens are the Mística palette as `light-dark()` pairs (same variable names, plus
>   `--topbar`, `--hover`, `--r-pill`, `--r-input`, `--sidebar-w`); the top bar, the sidebar
>   (`.sidebar`, `.dash-switch`, `.side-item`, `.side-group`, `.side-panels`, `.side-rail`), the
>   rail when `<html data-sidebar="collapsed">`, and a drawer below 900px (`.shell.nav-open`);
>   pill buttons, tags and status pills, Cloud Portal alerts, 16px cards, uppercase table heads.
> - `src/components/layout.rs`: `Layout` renders `header.topbar` (`NavToggle`, `BrandMark`,
>   *Telefónica Cloud Compute*, `ProjectMenu`, `WriteBadge`, `RegionMenu`, `UserMenu` as an icon)
>   and `.shell` with `Sidebar` and the page. `Sidebar` reads `nav.rs` (`groups_of`, the
>   `Group::visible` gating as before): the first group flat under *General*, the others as
>   `<details>` under *Infrastructure*, open on the active group. `MobileBar`, `NavSheet` and
>   `PrimaryNav` are gone. The ☰ collapses the sidebar (cookie `ml_sidebar`, rendered by
>   `app::shell` as `data-sidebar`, read by `initial_sidebar_collapsed`) or, narrow, opens the
>   drawer, which any navigation closes. Tests: `every_sidebar_entry_has_its_own_icon`,
>   `groups_of_matches_the_dashboard_of_its_paths`. `BrandMark` is one `<path>`: five
>   `<circle>`s failed to hydrate.
> - Login card and `<title>`: *Telefónica Cloud Compute*. i18n: `K::General`,
>   `K::Infrastructure`.
> - Clippy (ssr and hydrate) clean, 676 tests pass. Login page checked in the browser.
>
> Second round (user's review):
>
> - The project menu sits left of the region, on the right of the top bar.
> - A rail icon of the collapsed sidebar is a button: it expands the sidebar (`set_collapsed`,
>   also used by the ☰) and opens that group (`opened` signal in `Sidebar`).
> - Controls follow Mística as measured on its Storybook (skin `telefonica`): the *Mística
>   controls* block at the end of `style/main.css`. Pill buttons with the skin's hover/pressed
>   colours (secondary fills `#E5F0FF`, danger `#C82C1E`, 0.1s ease); checkboxes fill by an inset
>   shadow (0.3s) with a springy tick, radios scale their dot (0.2s), both native inputs; 12px
>   text fields and selects with a blue focus ring; menus and the dropdown open by fading and
>   growing (0.12s) with 8px items; tooltips fade and lift; dialogs grow from 0.8 (0.3s). Tables
>   stay at 14px; the sidebar is 256px.
> - Fix: *Show deleted* hid every live instance not changed in the window for non-admins
>   (`changes-since` alone). `fetch::servers_with_deleted` now lists as usual plus the
>   `DELETED` servers of the window (`with_deleted`, test
>   `show_deleted_keeps_the_live_servers_and_adds_the_deleted_ones`); the paged list adds them
>   to its first page. Checked on the test cloud: 4 live instances stay listed.
> - Mockup of the *Launch Instance* wizard with Mística's Stepper:
>   `new-branding/mockup/launch-wizard.html` (the 9 steps of `ops::instances`, the stepper's
>   animations: the bar fills over 1s, the current circle fills, a finished one shows a tick;
>   panes slide by direction; floating labels, select popups, chips, a loading button and a
>   snackbar). To view it with the fonts, copy it to `target/site/mockup/` and open
>   `http://localhost:3000/mockup/launch-wizard.html`.
> - Clippy (ssr and hydrate) clean, 677 tests pass.
>
> Third round: every wizard (`Dialog::wizard`, `components/dialog.rs`) shows Mística's Stepper
> instead of the left step list: `nav.stepper` with one `li.step` per step (classes `current`,
> `passed`, `done`, `bad`, `off`), a circle (number, tick, `!`) and a bar to the next step.
> Everything the list did stays: the required `*`, a click on any enabled step, `bad`/`done`
> only after a step was left (`attempted`), switched-off steps (`enabled_if`) faded and not
> clickable, Back / Next skipping them, submit only once valid. The pane gets the step's title
> (`h3.step-title`) over its help, slides in, and starts at its top (`pane_ref`). Pane controls
> restyled: transfer pickers (`.pick*`: filter field with a search icon, boxed tables, count
> badge), checkbox lists (`.multi`), Yes / No as two pills, date picker, key/value rows, file
> loader. Checked in the browser (dry run, nothing submitted): *Launch Instance* (states, a
> picker's filter 18 → 1 rows, jump to step 6) and *Create Network* (*Create Subnet* off fades
> the two subnet steps).
>
> Parity check against the previous build (the test cloud's deployment, same project):
> the controls of 54 Project, Admin and Identity pages, fetched as the server renders them (headings,
> buttons, inputs, selects, tabs, `<details>`, alerts outside table rows), are the same in
> both; the only difference was a session alert (SSO vs Keystone sign-in). The header menus
> hold the same items (*Help* and *Change password* come from `[ui] help_url` /
> `change_password_url`, empty in the local `moonlight.conf`). The one control lost was the
> dashboard switch when the sidebar is collapsed: it now stays as a column of icons
> (`dashboard_icon`, test `each_dashboard_has_its_own_icon`). The phone bar's *Group › Panel*
> line is gone; the breadcrumb says the same on every page.
>
> Fourth round: the sidebar follows Mística's SideNavigationBar as measured on its Storybook
> (`components-sidenavbar-bar--controlled-selection`, skin `telefonica`): 256px expanded, a 72px
> rail collapsed, the width easing over 0.35s (`cubic-bezier(.4, 0, .2, 1)`); the icons (20px)
> keep one x position, labels and chevrons shrink and fade, the *Infrastructure* title folds
> its height away, the dividers stay. A group's icon is the group's own row: clicking it on the
> rail expands the sidebar with the group open (`opened`); the separate rail buttons are gone.
> Project / Admin / Identity are the last rows (`.side-dash`, under a divider). Icons are `Icon`
> (a line path or filled paths); three are Mística's own, from `mistica-icons`: `IconApiFilled`
> (*API Access*; only the Vivo icon sets of that repo have the filled one, it is what the
> Telefónica skin renders), `IconSettingsCloudLight` (Admin), `IconPeopleNetworkLight`
> (Identity).
>
> Dark theme review against Mística (skin `telefonica` dark tokens in `mistica-web`; the
> Brandfactory *Theming* page: light, dark and OS-driven *auto*, WCAG 2.2 and EN 301 549) with
> contrast computed on every pair and an in-page audit of the live dark pages (overview,
> instances, the *Launch Instance* wizard open: 414 text elements, none under 4.5:1). Kept: page
> `#000522`, containers `#00182F`, text `#F7F7FF` / `#B0B6CA`, link `#227AFF` (4.52:1 on a
> container, Mística's own value), selected text `#80B3FF`, control `#6E7894`, top bar in the
> brand dark. Changed: status text and low backgrounds are Mística's turquoise `#75C0C7`,
> yellow `#E4C35C`, coral `#D6786B` on the flat `#00264D`; alerts show their kind by the border;
> dividers are white 20 % (was 14 %), `--line-2` is `borderHigh`; blue text on the selected
> background (pressed toggles, links in picked rows, the selected dropdown item) uses `#80B3FF`
> (`#227AFF` is 3.8:1 there, below AA).
>
> Left then: topology, Heat graph and jobs tray in dark and phone widths (both done in the
> seventh round). Help texts and the version line still say *Moonlight*.
>
> Sidebar highlight now as in Mística's sidenavbar (measured on the story): selected leaf = 2px
> accent bar at the rail edge plus a 8 % blue fill, hover 5 %, pressed 8 %; a closed or collapsed
> group holding the page shows the same. API access uses `IconTerminalConsoleLight`.
> Project/Admin/Identity keep their own look.
>
> Section pages: clicking a sidebar group opens `/project/section/<name>` or `/admin/section/<name>`
> (Mística DataCard-style cards: icon, description, live count of what the project owns, link), the
> breadcrumb's group links to it, Mística icons throughout. Column titles lose the entity prefix
> (*Name*, *Image*, *Type*). In Spanish the Compute section is *Cómputo*. Sidebar selection follows
> `data-sel` (the router's `A` ignored a reactive `class`). A destructive first row action with a
> menu is red on both halves. Left: counts for the Admin panels without a paged list. The
> mockup's *Where to start* strip is not wanted (user, 2026-12-02).
>
> Fifth round (2026-12-02, user's request):
>
> - A *Management* section (*Gestión*) under *Infrastructure*, in both views: *Identity* (now a
>   group with its panels), *API Access* and *Quotas*; *General* keeps the Overview. `nav.rs`
>   keeps its tables (breadcrumbs and gating unchanged): `managed`, `sections`, `view_of` split
>   them for the sidebar. The *Management* pages keep the view the user came from (a direct load
>   of one shows Project's).
> - Identity has a section page, `/identity/section/identity` (cards without counts; new
>   `LeadIdentity` and six blurbs); the *Identity* crumb links to it.
> - The bottom switch is two Mística chips, *Project* and *Admin* (40px, radius 24, the current
>   one filled), icons as before, icon-only and stacked on the collapsed sidebar; hidden for
>   users without the admin role.
> - Collapsed, a group's icon goes to its page and the sidebar stays collapsed (`opened` is
>   gone). Expanded, one group is open at a time: the page's after every navigation.
> - Groups roll open and shut as Mística's sidenavbar (`.side-roll`: `grid-template-rows` and
>   opacity over 0.35s, measured on the story); `<details>` became a link row plus a panel box.
> - Tests: `every_section_has_a_slug_that_finds_it`, `management_pages_keep_the_current_view`,
>   `each_view_has_its_own_icon`. Clippy (ssr and hydrate) clean, 683 tests pass. Checked in
>   the browser (Spanish, a session without the admin role): the roll-out and the switch between
>   groups mid-animation, folding on the group's own page, collapsed clicks (group, *Identity*,
>   *Quotas*) staying collapsed, no console errors.
>
> Sixth round (2026-12-02):
>
> - The view chips are stacked in both sidebar states (padding 16px, icon on the 26px column), so
>   collapsing only narrows them; checked with an admin session, along with the Admin view staying
>   on *Identity* and *Quotas*.
> - Project › Overview: *Limit Summary* and *Usage Summary* are two tabs, both mounted; a period
>   (`?start=&end=`) opens on *Usage Summary*.
> - Every tab bar follows Mística's tabs (58px, 18px medium, divider; 48px / 16px below 720px),
>   the selected line sliding 0.3s from the previous one (`details::slide_tab_line` and the
>   `tab-line` keyframes). Link tabs (Firewall) remount with their page, so they don't slide.
> - Link buttons no longer take the text colour (an old `a.btn` rule): *Download CSV Summary*,
>   API Access's downloads and the others are Mística secondary buttons; the CSV one has the
>   download icon.
> - Clippy (ssr and hydrate) clean, 683 tests pass.
>
> Seventh round (2026-12-02): dark theme, tabs and phone width checked in the browser.
>
> - Dark: network topology, a stack's Heat graph, the Template Generator and the jobs tray (mock
>   cards in the page) read well. Fixed: the job progress track was the card's own colour
>   (now `--donut-track`), and a job's stop message was plain ink (now `--danger-ink`).
> - Tabs: the line slides on instance, stack, topology and Overview tabs. *Firewall*'s link tabs
>   no longer mark two as `aria-current` (`exact=true`).
> - Phone (390px), fixed: tab bars wrapped to two rows (now one, scrolling sideways;
>   `scroll-initial-target` shows the selected one in browsers that have it); `.page-actions` and
>   long titles widened the page; titles are 28px below 720px; the wizard footer pushed
>   *Cancel* off screen (it wraps); the closed drawer's shadow showed at the left edge.
> - Fix found on the way: closing a dialog on a later wizard step threw *closure invoked
>   recursively or after being dropped*; `resize::ease_height` now removes its transition
>   listeners before dropping them (three open / step / *Cancel* rounds with no error).
> - The WASM, JS and CSS bundles are sent with `Cache-Control: no-cache`, so a browser
>   revalidates them after a deploy instead of keeping the old stylesheet (test
>   `bundles_are_revalidated_and_pages_are_left_alone`).
> - Clippy (ssr and hydrate) clean, 683 tests pass. Not checked: Admin pages and the view chips
>   at phone width (the session had moved to a project without the admin role).
>
> Section headers keep one size (2026-12-03): the leads wrap to one, two or three lines, so
> everything under them jumped when switching sections. `SectionPage` now lays every lead
> (`section::LEADS`) in one grid cell (`.section-hero-text`) and shows the current one, centred
> on the icon: the header is as tall as the longest at any width and in either language. Section
> pages also keep the scrollbar's room (`scrollbar-gutter: stable`). Test
> `every_section_lead_sizes_the_header`. Clippy (ssr and hydrate) clean, 684 tests pass.
> Measured on the six Project sections: the header and the title below it have the same position
> and size at 1502px (English, with *Identity* too), 1100px (Spanish) and 390px (English), and
> on the four Admin sections at 1502px (English). Not checked: classic scrollbars.
>
> Identity section cards (2026-12-03, user's request): *Projects* uses `IconFolderLight`
> (`mistica_icons::FOLDER`, now also the top bar's project menu) and *Users*
> `IconUserAccountLight` (`USER_ACCOUNT`). Clippy (ssr and hydrate) clean, 684 tests pass;
> checked in the browser.
>
> Last round (2026-12-03):
>
> - `public/favicon.svg` is the five-dot mark, white on a blue circle.
> - The user menu's icon is `IconUserAccountFilled` (`mistica_icons::USER_ACCOUNT_FILLED`,
>   user's request).
> - Every Admin section card with something to count now does (`fetch::panel_count`):
>   Hypervisors, Host Aggregates, Volume Types, Storage Pools, Group Types, RBAC Policies and
>   Metadata Definitions. Volume types, pools (`volume_pools_raw`) and RBAC policies are listed
>   alone, without the per-row and name requests of their panels. *Defaults* and *System
>   Information* have no count.
> - Fix: below 900px the closed drawer still cast the sidebar's shadow on the left edge.
> - README describes the new look; `CHANGELOG.md` is complete again, 0.4.6 to 1.0.3.
> - Help texts and the user menu's version line still say *Moonlight*, the software's name.
> - Clippy (ssr and hydrate) clean, 686 tests pass. Checked in the browser, nothing submitted,
>   at 390px with an admin session: the counts on the four Admin sections, the view chips in the
>   drawer, the new user icon, and the 20 Admin panels open without widening the page. The
>   drawer's shadow rule and the favicon were checked on the served files. Not checked: classic
>   scrollbars.

**Goal.** Moonlight looks like a Telefónica product: Mística, the Telefónica design system
(`mistica-web`, skin `telefonica`), as documented in `new-branding/` (`Template.pdf` /
`Template.svg`: blue cover header with the Telefónica mark, bold section headers over a grey
rule; `container.pdf`), and a layout that resembles the Telefónica Cloud Portal:

- A 56 px top bar in Telefónica blue `#0066FF`: menu button, the Telefónica mark and
  *Moonlight*, a divider, the current project as a dropdown; on the right the dry-run /
  read-only badge, region, jobs, help and the user menu as white icons.
- A 320 px left sidebar instead of today's utility, primary and secondary bars: a head block
  (large mark, cloud name, project) with a round blue collapse button on its edge, a
  *Project · Admin · Identity* switch, uppercase section labels (*General*, *Infrastructure*,
  *Related*), 40 px items with a blue icon and a chevron that open the panel group in place;
  the active item filled with `#0356C9` and white text. Collapsed, only the icons remain.
- Content: breadcrumb, uppercase pretitle, a 40 px regular-weight title, Mística pill buttons
  (radius 32 px, medium weight; primary fills blue, hover `#0356C9`), 48 px inputs with a 12 px
  radius, status tags as 24 px pills (turquoise ok, yellow warning, coral error, orchid
  building), alerts as the Cloud Portal boxes (blue 10 % fill with a blue border; yellow for
  warnings), cards with a 20 px radius.
- Dark theme from Mística's dark skin (`#000522` background, `#00182F` containers, `#227AFF`
  links), keeping today's `system | light | dark` switch (item 18).

**Implementation.**

- Tokens: replace the `:root` palette of `style/main.css` with the Mística values (from
  `mistica-web` `src/skins/telefonica.tsx`: `telefonicaBlue` `#0066FF`, `Blue70` `#0356C9`,
  `Blue10` `#E5F0FF`, greys `#F7F7FF` … `#031A34`, coral, turquoise, yellow, orchid), still as
  `light-dark()` pairs so the rest of the CSS keeps its variable names (`--primary`,
  `--accent`, `--ok`, `--err`, …). New tokens for the radii (`--r-button`, `--r-input`,
  `--r-container`, `--r-tag`). The mockup's `<style>` is the reference for every value.
- Layout: `src/components/layout.rs` `Layout` builds a top bar and an `aside` instead of
  `utility-bar` + `PrimaryNav` (`primary-bar`, `secondary-bar`). The sidebar reads the same
  `nav.rs` tables (dashboards, groups and panels, `Requires` gating), so nothing changes in
  routing or gating. The open group and the collapsed state live in a cookie or `prefs.rs`
  so SSR renders them without a flash. `MobileBar` becomes the menu button that opens the
  sidebar as a drawer below 900 px.
- Mark: the five-dot Telefónica mark (from `Template.svg`) replaces `MoonMark` in the header,
  the login page and `public/favicon.svg`.
- Font: `--font` already starts with `"Telefonica Sans"`; bundle it as `@font-face` rules
  over `public/fonts/Telefonica_Sans_{Light,Regular,Medium,Bold}.woff2` (300 to 700).
- Check every page in both themes and at phone width, and the contrast of `#0066FF` text on
  white (4.6:1) and `#227AFF` on `#000522`.

**Decisions** (user, 2026-12-01): a hard replace of the current look, no selectable brand (one
stylesheet, one layout); the top bar reads *Telefónica* (medium) *Cloud Compute* (light); the
Telefonica Sans files ship in `public/fonts/` (from `mistica-web` `assets/fonts`, MIT); the
sidebar has no head block (no mark, no cloud name, no round collapse button): the top bar's
menu button collapses it; no dry-run banner on the pages, the top bar pill is enough; the
login background images stay for now.

## 144. *Create Application Credential*: a Mística look for the dialog

> ✅ **Done** (2026-12-03), with two requests the user added while it was built: an (i) on
> *Expiration Date*, and the calendar and clock buttons inside their fields, as Mística's date
> field.
>
> - Pickers (`components/datetime.rs`): the popup's button sits inside the input (`.picker-field`,
>   a 20px icon 16px from the edge, measured on the story) with `IconCalendarLight` and
>   `IconTimeLight`; the popups are unchanged. *Now* is a round 44px chip with
>   `IconAlarmClockLight`, its tooltip and `aria-label` `K::NowUtcHelp` (`K::Now` is gone).
> - `K::TipExpiration` is now `TipExpirationDate` and `TipExpirationTime`, each about its own
>   field, in this dialog, *Store Secret* and *Order Key*.
> - Access rule examples: in the (i), as two code blocks (`TipBlock::Code`, fenced, verbatim),
>   from `ACCESS_RULES_EXAMPLE` in `ops/identity.rs`. `Field::help_code` and `.help-code` are
>   gone.
> - `InfoTip` measures its card (`widgets::tip_position`): right of the icon, under it or over it,
>   inside the window, scrolling when the window is shorter. This applies to every (i).
> - *Unrestricted*: red label, ring and fill, focused too (the old label rule never matched a
>   check's markup).
> - One-step dialogs' panes reach 14px into the right padding, so an overlay scrollbar no longer
>   covers the fields' right edge.
> - Not built: the mockup's floating labels and chips for *Roles* (they would reach other
>   dialogs; ask first).
> - Tests: `tip_code_blocks_keep_their_indentation`, `tips_stay_inside_the_window`. Clippy (ssr
>   and hydrate) clean, 686 tests pass. Checked in the browser, nothing submitted: the dialog in
>   English (light, 1502px) and Spanish (dark, 390px), the (i) card at 1502×758, 390×740 and
>   1200×420 (scrolls), the box ticked and focused unticked, *Now*, the time popup, *Store
>   Secret* with its calendar, and *Order Key*'s fields. Not checked: copying from the card with
>   a real mouse (a hit test at the code block lands in the card), classic scrollbars.

**Goal.** Identity › Application Credentials › *Create Application Credential* is brought up to
the look of item 143. The user calls it a wizard; it is a one-step dialog (`Dialog::form`,
`DialogSize::Medium`) and stays one. Four changes:

- **Mística controls** throughout: whatever in the dialog is still plain next to the *Launch
  Instance* wizard of item 143.
- **The access rule examples** (the JSON and the YAML block now printed under *Access Rules*, which
  take about ten lines of the dialog) move into the field's (i) tooltip.
- ***Unrestricted (dangerous)*** is red: the checkbox itself (ring, and fill when ticked) and its
  label.
- ***Now*** beside *Expiration Time* becomes an icon-only Mística chip with
  `IconAlarmClockLight`.

Horizon's fields, their order, the request and the one-time secret dialog do not change.

**Implementation.**

- *Controls.* Inputs, checkboxes, `.multi` lists, popups and buttons already take the *Mística
  controls* styles of `style/main.css`. Compare the open dialog with
  `new-branding/mockup/launch-wizard.html` and Mística's Storybook (skin `telefonica`), then fix
  what differs: the likely ones are the pickers' calendar and clock buttons and their hand-drawn
  glyphs (`components/datetime.rs`, `calendar_icon`, `clock_icon`), the *Roles* checkbox list
  and the *Access Rules* textarea. Open question: whether "Mística controls" also means the
  mockup's floating labels, or chips for *Roles*; neither exists in the app yet, and both would
  reach other dialogs, so ask before building them.
- *Examples.* In `ops/identity.rs::create_app_credential_dialog` drop `.help_code(…)` and add the
  two examples to the tooltip. `widgets::tip_blocks` trims every line and has no code block, so
  YAML's indentation would be lost: add a `TipBlock::Code` (fenced by lines of three backticks,
  kept verbatim, rendered as `<pre>` and styled under `.tip-card`), with a test. The example is
  the same in both languages: keep it in one place rather than twice in `K::TipAccessRules`.
  `K::AccessRulesHelp` loses its "For example:" in both languages and must stay within the
  footnote limits (AGENTS.md, *Add a dialog field*). This is the only `help_code` caller: remove
  `Field::help_code` and `.help-code` if nothing else uses them.
- *Tooltip fit.* `InfoTip` keeps the card on screen assuming about 340px of height; the longer
  card must not be clipped on a short window or a phone (measure it, or let it scroll). Open
  question: the example can be copied today; check that the pointer can move into the card to
  select it, and say so if it can't.
- *Red check.* `Field::danger` is only used here, and its rule
  (`.field.danger > label` in `style/main.css`) does not match a check's markup
  (`.field.check.danger > .check-head > label`), so check what shows today. Style the label with
  `--danger-ink` and the box with a `--danger` ring and fill, as `.ack input[type=checkbox]` does
  when ticked, including the focus rules at the end of the file, which would otherwise repaint
  it in the control colour.
- *Now chip.* `components/datetime.rs::TimePicker`: add `ALARM_CLOCK` to
  `components/mistica_icons.rs` from `IconAlarmClockLight` (`Telefonica/mistica-icons`, branch
  `production`, light, Telefónica skin; copy the SVG paths, don't draw them) and make the button
  a round chip with that icon, keeping `title` and adding `aria-label` (`K::Now`, `K::NowUtcHelp`,
  which says it fills the UTC time). `.chip` is the sidebar's view switch: reuse its look under a
  picker class without its sidebar sizing. The clock button next to it (`clock_icon`) must stay
  clearly different. `TimePicker` is shared, so Key Manager's *Store Secret* and *Order Key* get
  the chip too.
- *Verify.* Dry run, nothing submitted: the dialog in English and Spanish, light and dark, phone
  width; the tooltip's two examples with their indentation; the box ticked, unticked and focused;
  *Now* in the three dialogs that have a time.

## 145. Plugins that only admins manage

> ✅ **Done.** `[plugins] admin_managed` (env `MOONLIGHT_PLUGINS_ADMIN_MANAGED`; `qos` and `trunk`
> only, each also in `enabled`, else start-up fails) as designed below, with two differences.
> `needs::QOS` and `needs::TRUNK` now use a new `Requires::Manages` (the panels were their only
> uses; `QOS_GATEWAY` and `QOS_FIP` still use `Requires::Plugin`). `run_action` gates the new
> `OsAction::managed_plugins`, not `plugins()`, which also lists a router or floating IP *given* a
> QoS policy and would have refused members that use. The server gate is `api::manage_gate` /
> `may_manage` (role from the scoped token), on the QoS and trunk list and detail functions,
> `count_rows` and `panel_count`, which now takes each panel's plugins from the menu, so every
> plugin panel is gated there. `get_session_info` fills the roles from the token when detection
> fails, so admins keep the panels. The `ops/qos.rs` and `ops/trunks.rs` menus have no check of
> their own: only the gated pages show them. System Information marks the plugins *(managed by
> admins)*.
>
> Verified: both clippy variants and both `cargo doc` variants clean, `cargo nextest` 692/692,
> `rumdl` clean. In the browser on ttcp-dev (writes on, nothing submitted), as an admin with
> `admin_managed = ["qos", "trunk"]`: the Network section shows both cards with counts and System
> Information marks both plugins. **Not checked in the browser:** the view of a user without the
> `admin` role (covered by the `nav` and `api` tests only).

**Goal.** `[plugins] enabled` is one list for every user: enabling `qos` or `trunk` gives each
member the panel with its create, edit and delete actions. An operator wants some features
*managed* by admins and only *used* by others: a user picks a QoS policy for a router gateway or
a floating IP, but gets no Network QoS panel and creates, edits or deletes no policy.

**Design (agreed with the user, 2026-12-03).** The user first suggested two plugin lists, one
for admins and one for the rest. Agreed instead: keep `enabled` as the list of what the
dashboard offers and add the plugins whose management needs the `admin` role:

```toml
[plugins]
enabled = ["load-balancer", "orchestration", "qos", "trunk"]
admin_managed = ["qos", "trunk"]
```

With two lists, leaving `qos` out of the users' one would also take away their QoS selects, so
"use but not manage" needs a third state anyway; and two lists can disagree in ways that mean
nothing (on for users, off for admins). `admin_managed` is empty by default, so today's
configurations behave as before. Only `qos` and `trunk` may be listed, for now. Any other name,
or one of the two that is not in `enabled`, stops start-up, as unknown plugin names do. Env:
`MOONLIGHT_PLUGINS_ADMIN_MANAGED`.

For a user without the role, in an `admin_managed` plugin:

- the panel (Network QoS, Trunks) is hidden: not in the menu or its section page, not linked
  from other pages, and its list, detail and count server functions answer *Forbidden*. No
  read-only variant;
- its write actions (`OsAction::plugins` names the plugin) are refused;
- what only *uses* the feature stays: the *QoS Policy* selects (`ChoiceSet::QosPolicies`, the
  project's own and the shared ones) and the policy shown on a router.

Admins see and do what they do today.

**This is not the security boundary**, and the user knows it: that layer is the roles and
Neutron's `policy.yaml`, since anyone with a token can call Neutron directly. By default (check
it on the target release) Neutron already lets only admins create QoS policies, while members
may create trunks: the setting makes Moonlight stop offering what Neutron would refuse, or what
the operator does not want offered, and `CONFIGURATION.md` and `SECURITY.md` must say that
restricting trunks for real needs the Neutron policy too. A user still sees the policies shared
with the project, in the selects: that is what sharing is for. Hiding a policy from users is
done in Neutron, by not sharing it.

**Implementation.**

- `server/settings.rs`: `Plugins::admin_managed`, parsed by `plugins()`, checked to be a subset
  of `enabled`, in the env table, with tests. `moonlight.conf.example`, `CONFIGURATION.md`.
- `model`: `Capabilities` carries the list (set beside `plugins` in `api.rs::get_session_info`).
  `needs::QOS` and `needs::TRUNK` gate both panels and uses today, so split them: the panels and
  management actions need a new `Requires` (plugin enabled, and the role when admin managed;
  like `Requires::Plugin`, the configuration part must not fail open), while `QOS_GATEWAY` and
  `QOS_FIP` keep needing only the plugin and extensions. `components/nav.rs` uses the former,
  and so must the actions in `ops/qos.rs`, `ops/trunks.rs` and wherever a policy or trunk is
  linked.
- `api.rs`: one gate beside `plugin_enabled` that also reads the role from the token
  (`require_admin`, as the Admin dashboard does, not the cached capabilities). Call it in the
  QoS and trunk list and detail functions, in `count_rows` and `panel_count`, and in
  `run_action` for `action.plugins()`. Choice sets are not gated by it.
- `panel_count` today checks no plugin for `/project/qos` (nor for some other plugin panels):
  gate every plugin panel there while at it.
- Admin › System › System Information lists the enabled plugins (`pages/admin.rs`): mark the
  admin managed ones.
- Tests: settings; `Requires` for member and admin, detection failed included; each refused
  write; the QoS selects still offered to a member; nav and section cards for both.

**Out of scope.** QoS is managed where it is today, Project › Network, shown to admins only; an
Admin panel for every project's policies would be a separate item. Other plugins as admin
managed (`firewall`, `load-balancer`…): later, if asked; their uses elsewhere need the same
split of panel and use.

## 146. 🐞 FIX: deleting from a detail page leaves you on *This resource does not exist*

> ✅ **Done.** `components/leave.rs`: `Removal::of(&OsAction)` is one table of delete (and release)
> actions, each with its detail route and list. The dialog's submit (`components/dialog.rs`),
> after a run with `WriteMode::On`, leaves with `replace` when the current URL is the removed
> resource's own page. This replaced the design below (`OsAction::removes()` recorded by
> `DetailHeader`): nothing to register or clean up, the instance page's own header needs no
> change, and a child's row never matches. **A new detail page with a delete needs a line in that
> table** (a test checks each route against `app.rs`). Subnet and port pages go to their network
> (`ops::subnet_detail_items`, `port_detail_items` set `then_go`); the server group's detail
> items are gone. A delete from a page reached through an Admin list still shows the Project list.
>
> Verified: both clippy variants and both `cargo doc` variants clean, `cargo nextest` 696/696. In
> the browser on ttcp-dev with the server forced to dry-run: a real dry-run answer leaves a
> secret's page as it is; with the `run_action` response faked in the browser as a real run
> (nothing sent), a secret's page and an instance's go to their list, *Back* does not return, the
> result stays in the dialog, a subnet deleted from its network's row stays there, and from its
> own page goes to the network. **Not checked:** a real delete; the other pages in the browser.

**Goal.** Deleting a resource from the actions menu of its own detail page (seen with a secret,
Key Manager › Secrets) keeps the browser on that page: the action succeeds, the page refetches and
shows *This resource does not exist, or it was deleted. It may also belong to another project or
region.* Horizon goes back to the list. Moonlight should too, for every resource with a detail
page. In dry-run nothing is deleted, so the page stays.

**Cause.** The mechanism exists but is barely used. `Dialog::then_go` (`components/dialog.rs`)
navigates after a real run, before `Dialogs::version` is bumped, and only *Delete Server Group* on
its detail page (`ops/images.rs::server_group_detail_items`) and the Heat launch and change pages
set it. Every other detail menu reuses the list row's items, which have nowhere to go back to.

**Implementation.** Decide it in one place rather than add a `*_detail_items` function per
resource, which the next detail page would forget:

- `model/action.rs`: `OsAction::removes() -> Option<&str>`, the ID (key pairs: the name) of the
  resource the action makes disappear, `None` for everything else. Check the variants that carry
  more than an ID (`LoadBalancerDelete`, `VolumeGroupDelete`, `StackDelete`, `FloatingIpRelease`).
- `pages/details.rs::DetailHeader`: record in `Dialogs` the page's resource ID (route parameter)
  and its list `href`. In the dialog's submit, after a run with `WriteMode::On`, an action whose
  `removes()` is that ID goes to that `href`. A child's row (a subnet on the network's page, a
  listener on the load balancer's) has another ID, so the page stays. Clear the record when the
  page is left.
- Use `replace` in `NavigateOptions`, so *Back* does not return to the page that is gone.
- `pages/instance_detail.rs` builds its own header: record the same there (`/project/instances`).
- `server_group_detail_items` and the `back` argument of `group_items` then go away. The Heat
  pages keep `then_go`.

Detail pages with a delete (or release) in their menu, to check one by one: instances, images,
key pairs, server groups, volumes, snapshots, backups, volume groups, group snapshots, networks,
subnets, ports, routers, security groups, floating IPs, trunks, firewall groups, policies and
rules, QoS policies, load balancers, secrets, containers, stacks, metadata definitions, and
Identity's projects, users, groups and application credentials.

Instances and stacks (and load balancers) are removed asynchronously: leave at once all the same,
as Horizon does; the list shows the *Deleting* state and polls.

Tests: `removes()` for each delete variant and `None` for a few others; the ID match (own
resource, child row, dry-run). In the browser, dry-run only shows that the page stays; the
redirect itself needs a real delete on the test cloud, with the user's go-ahead.

**Open questions.** A subnet's or port's page links back to *Networks* in its header: going to the
parent network's page would be more useful (proposed, if the ID is at hand). Admin lists link into
the Project detail pages, so after a delete from one reached that way the Project list shows;
going back in history instead would keep the user in Admin.

## 147. *Launch Instance*: a new layout, with a *Metadata* step

> ✅ **Done** (all five slices), in 1.0.9; reviewed by the user in the browser.
>
> Built:
>
> - *Stepper and widths.* Bars keep 8px from both circles in every wizard.
>   `Field::width(FieldWidth)`. Wizards with more than six steps: narrower labels, none from 761
>   to 1039px, *Step n of N* with a progress bar and a `! <step>` shortcut below 760px. Below
>   520px every wizard's submit button has its own line.
> - *Metadata.* A tenth step with *Create Image*'s editor and the `OS::Nova::Server` catalog;
>   `LaunchSpec.metadata`, sent only when present, `--property` in the CLI equivalent. Its errors
>   are translated (`metadata_problem`).
> - *Controls* (`dialog::Look`, opt-in per field, `components/controls.rs`): counter (hold to
>   repeat), switches, zone chips in `az_color` (a select above five zones), boot source cards,
>   disk partition chips, floating labels on name, description and volume size.
> - *Single lists* (`pick::PickList`) for every pick of the wizard: search, radios or check
>   boxes, *No key pair* / *No server group* rows, numbered chips for networks, ports and security
>   groups, dragged or moved with the arrow keys (*Delete* drops one). Other dialogs keep the two
>   tables.
> - *Flavor filters.* `[launch] flavor_families` (`prefs::FlavorFamily`; documented in
>   `CONFIGURATION.md` and `moonlight.conf.example`) and VCPU chips in fixed ranges 1–2, 3–8,
>   9–16, 17+ (the mockup's ranges left gaps); a range with no flavor has no chip.
> - Also: below 520px *Add from catalog* takes its own line, in every metadata editor.
>
> Verified: `cargo fmt --check`, both clippy and both `cargo doc` variants clean, `cargo nextest`
> 708/708. In the browser on the test cloud, nothing submitted: the counter (click, held to 100,
> typed 500 clamped), zone chips and arrow keys, boot source cards, switches in dark and light,
> the lists, 207 flavors split over the six families, chip reordering and removal, the metadata
> step, Spanish with ten step labels at 1040px, 900px, and a 390px phone with no sideways
> overflow. Disabled flavors, key pairs and server groups had no data in the project used: checked
> by editing the choices the page received. **Not checked:** dragging with a real mouse or finger
> (pointer events were simulated), a screen reader, and a launch with metadata against the cloud.
> Checked afterwards in the real dialog at 390px in Spanish: a row without a key shows the
> translated error, and *Add from catalog* and its open list take the full width on their own line.
> A metadata error now outlines the entries only, not the *Add from catalog* picker.
>
> **Layout proposed, revised after two reviews and approved by the user on 2026-12-05.** Clickable
> mockup: `new-branding/mockup/launch-wizard-v2.html` (made-up data; `#1`…`#10` opens a step;
> search, family and VCPU filters, the counter, reordering and the boot source's rules work; *Load
> from file* is drawn only). `/new-branding/` is
> git-ignored, so committing it takes `git add -f`. To view it with the fonts, copy it to
> `target/site/mockup/` and open `http://localhost:3000/mockup/launch-wizard-v2.html`. Built
> slice by slice.

**Goal.** *Launch Instance* is easier to read and use, with Mística's controls instead of
Horizon's, and the one Horizon step end customers miss:

- *Stepper.* The space around the bars is uneven: measured on the running app, each bar starts
  8px after its circle and ends 0px before the next. Both sides get the same 8px.
- *Widths.* Every field is 992px wide in the 1040px dialog, *Count* and *Volume Size* included.
  A field is as wide as its content; only tables and the script use the whole pane.
- *Metadata* is added as the last step, as in Horizon. *Scheduler Hints* stays out on purpose:
  end customers don't need to know about them.
- *Controls*, per step (mockup). The step order and Horizon's rules (sizes, disabled flavors,
  required steps, submit only once valid) and the `[launch]` settings do not change.

| Step            | Today                     | Proposed (Mística component)                       |
| --------------- | ------------------------- | -------------------------------------------------- |
| Details         | four full-width inputs    | name and description 640px; zone chips in their    |
|                 |                           | colour; *Count* as a Counter that speeds up held   |
| Source          | select, Yes / No, two     | selectable cards; Mística's Switch; only what      |
|                 | tables                    | applies is shown; one list, radios, image pills    |
| Flavor          | *Allocated* / *Available* | one list with radios, search, family and VCPU      |
|                 |                           | chips; the reason under a disabled flavor's name   |
| Networks, Ports | *Allocated* / *Available* | one list, checkboxes; picked ones above as         |
|                 |                           | numbered chips, dragged into order                 |
| Security Groups | *Allocated* / *Available* | the same as *Networks*, with name and description  |
| Key Pair        | *Allocated* / *Available* | search, one list with radios; *No key pair* first, |
|                 |                           | unless `requires_keypair`                          |
| Configuration   | full-width select,        | script up to 800px; *Disk Partition* as chips;     |
|                 | checkbox                  | *Configuration Drive* as a Switch                  |
| Server Groups   | *Allocated* / *Available* | one list with radios, *None* first                 |
| Metadata        | missing                   | key / value rows, *Add from catalog*, *Add custom* |

Decided in the review:

- *Zones.* Each zone chip has the colour of its pill in *Instances* (`widgets::az_color`, a hash
  of the name, so the same everywhere); the picked one is also tinted and ringed.
- *Counter.* One step per click or key press; held, it repeats after 400ms, faster and faster, then
  in tens, within 1 to 100. The number can also be typed. No note about holding.
- *Source.* *Create New Volume* shows for images and instance snapshots, unless
  `hide_create_volume`; *Volume Size* only when a volume will be created (so never for *Volume* or
  *Volume Snapshot*); *Delete Volume on Instance Delete* only when booting from a volume. These
  are today's `show_if` rules. Images keep their `[images] pills`.
- *Security groups* can be dragged like networks. Their order changes nothing in Nova or Neutron
  (rules add up); a network's order sets the interface order.
- *Admin password* is left out of the new layout for now. `[launch] can_set_password` is off by
  default; the redesign leaves its field as it is.
- *Metadata* is edited as in *Create Image*'s *Metadata* step: *Add from catalog* and *Add
  custom*, with no other suggestions.
- *Flavor families* are named by their letters and set in `moonlight.conf` (slice 5).

On a phone the ten circles don't fit: the stepper becomes *Step n of 10* over a progress bar
(Mística's ProgressBar), and the footer's submit button takes its own line.

**Implementation.** In slices, each one usable on its own:

1. *Stepper and widths.* `style/main.css`: `.step` gets `padding-right` equal to its `gap` (0 on
   the last; 4px below 760px), and the phone progress bar (markup in `components/dialog.rs`,
   `nav.stepper`; with ten steps check 760–1040px too, and the Spanish labels). Replace the
   `short` / `half` flags' use in this wizard with a width per field (a `Field` builder with a
   few sizes), so other dialogs don't change. Reaches every wizard through the stepper fix.
2. *Metadata step.* `LaunchSpec` (`model/write.rs`) gets `metadata: Vec<(String, String)>`
   (`#[serde(default)]`), checked with `model::validate_metadata`, sent as `metadata` in
   `POST /servers` (`server/actions/compute.rs`, `ServerLaunch`), omitted when empty. In
   `ops/instances.rs::launch_with` a `Field::key_values(…).catalog("OS::Nova::Server")`, the
   editor of *Create Image* and *Update Metadata* as it is, and a last `Step`. Strings in both
   languages (`i18n.rs`), the CLI equivalent's `--property`
   (`model/cli.rs`), the doc comment "without Scheduler Hints and Metadata". Tests: dry run
   asserting the exact body, with and without metadata; repeated and empty keys refused.
3. *Simple controls.* New presentations in `components/dialog.rs`: counter (`Kind::Number`,
   with the hold-to-repeat above; the timer stops on release, lost pointer and dialog close),
   switch (`Kind::YesNo` / `Kind::Check`), chips and cards (static or short `Kind::Select`; zone
   chips take `az_color`, a select above five zones), number suffix, floating labels. All opt-in
   per field, so the other dialogs keep their look. Radios and arrow keys must work from the
   keyboard. Mística's Switch, measured on its Storybook (skin `Telefonica`): 42 by 22px, a 34
   by 14px track, a 20px thumb moving 20px in 0.25s `cubic-bezier(.5, 1.35, .77, 1)`; track /
   thumb off `#6E7894` / `#D1D5E4`, on `#D1D5E4` / `#0066FF` (dark `#B2D1FF` / `#227AFF`).
4. *Lists instead of transfer tables.* A single-list presentation of `Kind::Pick` in
   `components/pick.rs` (same value format, `pick::columns`, `block` reasons, `ImagePills` from
   the choices' `tags`), with search on every list, key pairs included. Opt-in, so *Resize*, the
   security group dialogs and the firewall dialogs keep the two tables until asked. Ordered
   picks (networks, ports, security groups) get the chip bar: drag with pointer events (HTML5
   drag and drop does not work on touch), arrow keys from the keyboard, on top of
   `pick::allocate` / `move_up`. A picked row stays visible when a filter hides it.
5. *Flavor filters.* The test cloud's project offers 207 flavors in 24 name prefixes: search
   alone is not enough. VCPU chips come from the choices' `Facts`. Families (agreed) come from a
   new `[launch]` setting matching flavor names, in chip order, the first match winning, `*` and
   `?` as wildcards:

   ```toml
   [launch]
   flavor_families = [
     { name = "A", match = ["A?.*", "AP*"] },
     { name = "C", match = ["C?.*", "CP*"] },
     { name = "M", match = ["M?.*", "MP*"] },
     { name = "GH", match = ["GH*"] },
     { name = "GL", match = ["GL*"] },
     { name = "HP", match = ["HP*"] },
   ]
   ```

   Empty (the default): no family chips, so no cloud's naming is built in. A flavor that matches
   none shows only under *All*; a family with no flavor has no chip. Names are shown as written,
   in both languages. Check how `server/settings.rs` layers an array of tables (and whether it
   needs an environment variable form), fail start-up on an empty name or pattern list, add it to
   `moonlight.conf.example`, and keep the matching a pure function in `pick.rs` with tests.
   Not chosen: a flavor extra spec, which would need an admin to tag every flavor.

Verify each slice in the browser in dry run, nothing submitted, in both languages, light and
dark, at 1440px and phone width.

**Open questions.**

- Grouping the `P` prefixes (`AP`, `CP`, `MP`) under their base letter, as in the example, is
  an assumption: it only changes `moonlight.conf`.
- Floating labels (in the mockup, not objected to) would make this wizard differ from the other
  dialogs: assumed fine, with the other wizards and pickers left for item 148.
- "Create Instance" in the request is today's *Launch Instance* (Horizon's name): the button and
  title are kept unless asked.
- Ten steps, as in Horizon, are kept (the review did not ask to merge any).

## 148. The other wizards, laid out as *Launch Instance*

> ✅ **Done** (six slices). Slice 1: *Create Load Balancer* (`octavia.rs`), on branch
> `other-wizards-layout` (stacked on PR #33). Mockup approved by the user:
> `new-branding/mockup/lb-wizard.html` (git-ignored; `git add -f`). Switches for every admin
> state, *Create …* and *Advanced options* toggle and the pool TLS toggle; chips for the listener
> protocol (kept as chips although seven values, by the user's choice), algorithm, persistence and
> HTTP method; zone chips for the availability zone; floating labels and widths on names, port,
> connection limit (typed, not a counter: the limits are large), timeouts (`ms`) and monitor
> delays (`s`); the monitor type stays a select (six values). *Insert headers* stays a checkbox
> list (no chip look for multi-selects). The helpers are shared, so the standalone listener, pool
> and monitor dialogs get the same look. Requests unchanged. Verified: both clippy variants clean,
> `cargo nextest` 708/708, wizard opened in Spanish in dark theme on the test cloud (steps 1 and
> 2 seen, the rest checked by DOM), nothing submitted. **Not checked:** light theme, 390px phone,
> *Create Listener* standalone dialogs by eye. Left: slices 2–6 (see the table below).
>
> Revised after the first review: each step starts with its *Create …* switch and the admin
> state beside it, then the name; the load balancer's admin state leads step 1. Subnet, flavor
> and monitor type are floating selects (`Field::floating` now works on selects), the monitor's
> delay, timeout and retries share one line (`Field::quarter`; the wizard grid has twelve columns
> now, every earlier span doubled), the HTTP fields and timeouts sit in pairs. The availability
> zone is a floating select beside the flavor (not zone chips), and the unit suffixes are gone
> (the labels already say *(s)* and *(ms)*). Checked afterwards, nothing submitted: light theme,
> the advanced listener options, 900px, 700px (quarter fields two a line), and a real 390px
> viewport on all five steps (no sideways overflow; the quarter fields take a line each below
> 520px, as their labels truncate otherwise). The standalone listener, pool and monitor dialogs
> could not be opened (the test project has no load balancer). The mockup was not updated.
>
> Slice 2 built (1.0.11): *Create Network* (Project and Admin) and *Create Subnet* in
> `networks.rs`. Mockup `new-branding/mockup/network-wizard.html`, approved with *Create subnet*
> under the name. Step 1: admin state, name, *Create subnet*; Admin adds project and provider type
> (floating selects, a line), physical network and segmentation ID, MTU, zone hints, and *Shared*
> and *External* switches at the end. The subnet steps (`subnet_steps`, shared by both wizards and
> *Create Subnet* from a network's *Associated subnets*, which is now a two-step wizard too):
> name, CIDR beside *IPv4* / *IPv6* chips, gateway beside *Disable gateway*; DHCP beside the IPv6
> mode, pools and DNS side by side, host routes below. `.switch.half` aligns with a 56px box.
> Verified in the browser (dark, Spanish, nothing submitted): Project steps 1–2, *Create Subnet*
> steps 1–2 with IPv6 chosen. Checked later (1.0.14, an admin project): the Admin variant, its
> three steps on desktop (dark) and at 390px (light). That found *Availability Zone Hints*
> failing on the test cloud (Neutron answers 400 to the filtered zone list): `NetworkZones` now
> lists unfiltered, as `RouterZones` does. The cloud has no network zones, so the field itself
> has not been seen. The Project variant was not checked in light theme or at narrow widths.
>
> Slice 3 built: *Create Port* (`networks.rs`) and *Edit Port* (`instances.rs`),
> also reached from an instance's *Interfaces*. Mockup `new-branding/mockup/port-wizard.html`,
> approved with the subnet as a filterable dropdown and draggable group chips. Info: admin state
> and port security switches (port security leads, as it opens step 2), the name, VNIC type beside
> the MAC address, device ID beside device owner, subnet (dropdown with filter) beside the fixed
> IP; *Edit Port* has the switches, name and VNIC type. Security groups: the `PickList` of
> *Launch Instance* (filter, check boxes, numbered chips, `Look::List`; the chips drag and move
> with the arrow keys as built in 147). Requests unchanged. Verified: both clippy variants clean,
> `cargo nextest` 708/708, and in the browser on the test cloud, nothing submitted: *Create Port*
> both steps (picking groups, reordering the chips by arrow keys and by dragging, the subnet's
> filter box), *Edit Port* both steps (current group preselected, port security off closes step
> 2) in Spanish dark theme, and *Create Port* in light theme on a 390px viewport (no sideways
> overflow). **Not checked:** *Edit Port* opened from an instance's *Interfaces*, light theme or
> narrow widths for *Edit Port*.
>
> Slice 4 built (1.0.13): *Create Image*, Project and Admin (`images.rs`). Mockup
> `new-branding/mockup/image-wizard.html`, approved after the user split the details in two:
> *Image Details* (name, description, now one line), *Source and Settings* (Admin's project;
> source as chips, then the URL or the file; format, architecture, minimum disk and RAM on one
> line; AMI's kernel and ramdisk; visibility as translated chips; *Protected* switch), then
> *Metadata*. New `Field::help_for` (help shown only while the field has a value: the *None*
> note). *Edit Image*, a one-page form, is unchanged. Request unchanged. Verified: both clippy
> variants clean, `cargo nextest` 708/708, and in the browser, nothing submitted: steps 1 and 2
> in Spanish dark (URL, file, none, AMI), Admin step 2, and light theme on a 390px viewport (no
> sideways overflow). **Not checked:** picking a file, step 3, English.
>
> Slice 5 built (1.0.17): *Create Firewall Group* (`firewall.rs`). Mockup
> `new-branding/mockup/firewall-wizard.html`, as the user shaped it: three steps, *Firewall
> Group* (admin state switch, name, description), *Policies* and *Ports*. *Policies* has a
> centred diagram with the Heat icons (`components/flow.rs`, `Step::figure`), then ingress and
> egress on one line, each with a direction arrow (`Field::lead`) and, instead of the (i), a
> longer line with an example (allowed in `LONG_FOOTNOTES`). *Ports*, *Add Port* and *Add
> Policy*'s rules are `Look::List`. *Edit Firewall Group* is unchanged (keeps the (i)).
> Requests unchanged. Verified: both clippy variants clean, `cargo nextest` 709/709.
> **Not checked:** the built dialogs in the browser.
>
> Slice 6 built (1.0.19): *Create Flavor* / *Edit Flavor* and *Create Host Aggregate*
> (`admin_compute.rs`). Mockup `new-branding/mockup/compute-wizard.html`, approved with the
> flavor ID empty by default (was `auto`). Sizes are floating boxes, two lines of three;
> projects and hosts are `Look::List`, also in *Modify Access* and *Manage Hosts*. A line over
> *Create* / *Edit Flavor*'s projects says *Public* or *Private* (`Field::summary`; not in
> *Modify Access*, where picking none does not make a flavor public). Picks that are no longer
> choices keep a row (`Field::keep_unknown`). Hosts show *Disabled* / *Down* pills.
> Requests unchanged. Verified: both clippy variants clean, `cargo nextest` 712/712, and on the
> test cloud, nothing submitted: both wizards in Spanish dark, *Modify Access* opened, *Create
> Flavor* step 1 at 390px light. **Not checked:** the host pills (no host is disabled or down
> there), *Manage Hosts*, *Edit Flavor*, English.

**Goal.** Every multi-step wizard reads and behaves like *Launch Instance* (item 147): fields
sized to their content, Mística's controls, one searchable list for picks. The agreed practices
are in `AGENTS.md`, *Lay out a multi-step wizard*: read them first. Step order, rules and the
requests sent do not change.

**Implementation.** Mostly `.width()`, `.look()` and `.floating()` on existing fields
(`components/dialog.rs`; controls in `components/controls.rs` and `pick::PickList`), one wizard
per slice, each with its own mockup and review. The stepper and footer fixes of item 147 already
reach all of them. Candidates, in the suggested order (a first reading of the code, to be
settled in each mockup):

| Wizard (file in `components/ops/`)               | Likely changes                           |
| ------------------------------------------------ | ---------------------------------------- |
| *Create Load Balancer* (`octavia.rs`)            | switches for the *Create …* and admin    |
|                                                  | state fields, zone chips, widths for     |
|                                                  | ports and timeouts; member rows as today |
| *Create Network*, Project and Admin              | switches, *IP version* as chips, widths  |
| (`networks.rs`)                                  | for CIDR and gateway                     |
| *Create Port* (`networks.rs`), *Edit Port*       | switches; security groups as one list    |
| (`instances.rs`)                                 | with chips                               |
| *Create Image* (`images.rs`)                     | widths, switches                         |
| *Create Firewall Group* (`firewall.rs`)          | one list for its picks                   |
| Admin flavor and host aggregate forms            | widths, counters or switches where they  |
| (`admin_compute.rs`)                             | fit, one list for picks                  |

Check each with the tests of its file (the built action must not change) and in the browser as
the practices say.

**Open questions.**

- `Look::Counter` needs a maximum: optional numbers where empty means unlimited (*Connection
  Limit*) and ports probably stay typed fields with a width.
- Whether long selects (subnets, flavors of a load balancer) become lists or stay selects.

## 149. Upgrade `openstack_sdk` from 0.22.8 to 0.24

> ✅ **Done.** 2026-12-08, version 1.0.21. The user signed in by password on the test cloud.
> WebSSO and TOTP sign-ins were not tried; WebSSO reads the token with the same code
> (`os::login_result`).
>
> - `openstack_sdk` 0.24 with `key_manager` off, `json-patch` 5 (the SDK's), `jiff` 1 in place of
>   `chrono` in Moonlight's own code (the open question: done in the same change).
> - SDK changes that reached the code: Glance's import is now `image::import_26` (typed method
>   name, `id`), and a token's expiry is `TokenTimestamp` (`os::token_expiry`). Barbican uses
>   `ServiceType::KeyManager`; endpoint resolution is unchanged.
> - Compared the generated modules and the core, auth and TLS code of both releases: microversion
>   negotiation and discovery are unchanged. A `ca_file` with no usable certificate now fails.
> - `chrono` left the tree in 1.0.22: `openstack_sdk` 0.24 asks for
>   `openstack-sdk-auth-oidcaccesstoken` "0.22", and its 0.22.9 is built on the new auth core
>   (1.0.21 had locked 0.22.7 and kept the advisory ignored).
> - Verified: both clippy variants and both `cargo doc` variants clean, 714 tests, `cargo deny
>   check` ok. On the test cloud, reads only: 45 list and detail pages returned 200 with no error
>   (Barbican included), a session cookie from the previous build was accepted, and the date and
>   time pickers of *Create Application Credential* work (not submitted).

**Goal.** Run on the current SDK (gtema/openstack). 0.24.0, released on 2026-12-07, fixes the
loading of CA files (PEM or DER, failing loudly) and starts a Key Manager integration (item
150). Nothing changes for users.

**Implementation.** `Cargo.toml` (`openstack_sdk` with `default-features = false`; leave the new
`key_manager` feature off, that is item 150). It needs Rust 1.96 or later. Read the 0.23.0 and
0.24.0 release notes first. What to check:

- **Key Manager calls.** `openstack_sdk_core` now has `ServiceType::KeyManager`. Moonlight's
  `JsonRequest::key_manager` (`server/actions/mod.rs`) uses
  `ServiceType::Other("key-manager".into())` and writes `v1/` into the path, because the catalog
  lists Barbican unversioned. Verify that the endpoint is still found and that the new version
  discovery does not give `/v1/v1/`. Check the Key Manager panels, and *Create Load Balancer*'s
  certificate choices, against the test cloud.
- **Configuration.** 0.23.0 splits `CloudConfig` into public and secure parts, and changes the
  loading of external auth plugins: `server/os.rs` (`config_for`, `connect`), with `cacert` and
  `verify`. `auth_cache: Some(false)` must stay (AGENTS.md: never write tokens to disk). Sign in
  by password, TOTP, application credential and WebSSO.
- **Breaking in 0.24.0.** The `RawQuery` traits are gone (no use found in `src/`), and `chrono`
  is replaced by `jiff`. Moonlight still depends on `chrono` itself, so the RUSTSEC-2026-0543
  entry of `deny.toml` stays until it moves too (see *Also pending*); update its reason.

Both clippy variants, `cargo nextest` (the dry-run tests must build the same requests),
`cargo deny check`, and a read of every panel group on the test cloud.

**Open question.** Move Moonlight off `chrono` in the same change, or separately (proposal:
separately).

## 150. Key Manager on the SDK's own module

> ✅ **Done.** Every Barbican request is built by `openstack-sdk-key-manager` 0.1.0 (feature
> `key_manager`); `JsonRequest::key_manager` is gone. `os::discover` now discovers `key-manager`,
> so paths are `secrets`, not `v1/secrets` (dry-run previews show them so). ACLs use `acl::acl`
> (`PUT`; `acl::set` is a `PATCH`). Lists still page by `offset` with the 50-page cap
> (`fetch::km_all`), not through `paged`, which would follow Barbican's `next` URL; `fetch::Whole`
> keeps the outer key for lists, ACLs and quotas.
>
> Checked on ttcp-dev (project *pokemon*, writes on): the three lists and detail pages, payload
> (text with non-ASCII, and binary, both returned unchanged), store, container, both order types,
> bulk and background deletes, ACL set and reset on a secret and a container, quota usage, *Edit
> Quotas* of another project, and the load balancer certificate picker. All test resources were
> deleted. *pokemon* now has a quota record it did not have before (`secrets = -1`).
> Not checked live: lists over 100 items, and *Edit Quotas* on the session's own project (same
> request).
>
> Secret hygiene is slightly weaker: the SDK's copy of an order's passphrase and of the JSON body
> are not wiped. Reading the ACL of a secret another user created answers 403 there, as before the
> change.

**Goal.** Replace Moonlight's hand-written Barbican requests with the SDK's, once upstream
completes them, as every other service with an SDK module does. Nothing changes for users.

**Implementation.** Blocked on upstream: `openstack-sdk-key-manager` 0.1.0 (2026-12-07,
`openstack_sdk` feature `key_manager`) is a first, generated scaffolding. It already has
modules under `v1/` for secrets (with payload, metadata, ACL and consumers), containers,
orders, quotas, secret stores and transport keys. Before adopting it, review each call Moonlight
makes against the crate: path, query, body and headers, and what it does not cover. Pay
attention to what item 55 built by hand: the unversioned catalog endpoint, `limit`/`offset`
paging, the payload read (`Cache-Control: no-store`, asked in the secret's own content type,
possibly binary) and IDs taken from `*_ref` URLs.

Code to move: `server/actions/keymgr.rs`, `JsonRequest::key_manager` (`server/actions/mod.rs`),
the Key Manager reads in `server/fetch.rs` and `server/mapping/keymgr.rs`, and the other users
of Barbican (load balancer certificates, quotas). The dry-run tests assert the requests, so they
show any difference. If this lands before item 59 (preferred secret store), build 59 on the
crate's `secret_store` module.

**Open question.** What "completed" means: wait for a later release of the crate (check its
changelog at each SDK upgrade), or adopt call by call as each one proves right.

## 151. ✅ Volumes: list and cancel pending volume transfers

> ✅ **Done.** `Volume::transfer` holds the pending transfer's ID and name, filled by
> `fetch::pending_transfers` (`GET os-volume-transfer/detail`, then
> `mapping::volume_transfers`) in the volume list, its paged form and the detail page, only
> when a volume there is `awaiting-transfer`; a failure is logged and leaves the menu item out.
> New `OsAction::VolumeTransferCancel` (`DELETE /os-volume-transfer/{transfer_id}`) with a
> destructive *Cancel Transfer* in `volume_items`; the detail page shows the transfer's name and
> ID. Tests: the dry-run request, the mapper and the menu.
>
> Checked on ttcp-dev (writes on, project *pokemon*): a 1 GiB test volume offered, cancelled
> (*available* again) and deleted. The list took 3 calls with the transfer pending, 2 without.
> Project dashboard only: Admin › Volumes has no *Cancel Transfer*.

**Goal.** A volume offered to another project stays `awaiting-transfer` until it is accepted.
Moonlight can create and accept a transfer (item 22) but not withdraw one, so a wrong or
unwanted offer can't be undone from here. Horizon has *Cancel Transfer* on the volume.

**Implementation.** `os_volume_transfer::list_detailed` to find the transfer of a volume (`id`,
`volume_id`, `name`) and `os_volume_transfer::delete` to cancel it, the same legacy API as
create and accept. New `OsAction::VolumeTransferCancel { transfer_id }` with its function in
`server/actions/block_storage.rs` and a dry-run test. In `components/ops/volumes.rs`, a
destructive *Cancel Transfer* on `awaiting-transfer` volumes. The menu only has the volume, so
either the server looks the transfer up by `volume_id` or the action takes the volume ID; prefer
a lookup in `fetch.rs` made only for volumes in that state. Show the transfer's name on the
volume detail page. Never show or store the authorization key: Cinder doesn't return it again.

## 152. *Retrieve Password* on instances

**Goal.** Images such as Windows write a generated administrator password to Nova's metadata,
encrypted with the instance's public key. Horizon's *Retrieve Password* shows it after the user
supplies the private key, when `OPENSTACK_ENABLE_PASSWORD_RETRIEVE` is on (off by default).

**Implementation.** `compute::v2::server::server_password::get_21` returns the encrypted,
base64 text; read it through `fetch.rs` and a server function, with `Cache-Control: no-store`
as *Show Payload* does. A setting in `moonlight.conf`, off by default (`CONFIGURATION.md`,
`moonlight.conf.example`, `SECURITY.md`). The menu item goes in `instance_items`
(`components/ops/instances.rs`) for instances that have a key pair.

The private key **must never reach the server**: read it from a file or a text box and decrypt
in the browser, wiping it afterwards. **Open question.** How to decrypt: Nova uses RSA PKCS#1
v1.5, which WebCrypto doesn't offer for decryption, so it needs a Rust RSA crate in the WASM
build. Check its advisories with `cargo deny` first (the `rsa` crate has had a timing one,
RUSTSEC-2023-0071) and its effect on the bundle size. Fallback: show the encrypted text with the
`openssl` command that decrypts it.

## 153. Admin › Hypervisors: *Evacuate Host* and *Migrate Host*

> 🚧 **In progress** (2026-12-13): built, its dialogs not yet seen on a real host.
> `compute_service_items` adds *Evacuate Host* for a `nova-compute` that is down
> (`needs::EVACUATE`, compute 2.29) and *Migrate Host* for a disabled one. Both dialogs list the
> host's instances, all ticked (`ChoiceSet::HostInstances`, admins only, Nova's `host` filter with
> `all_tenants`; `Field::all_picked`), offer a target or the scheduler, and send one action per
> instance as a batch. *Evacuate* (`OsAction::ServerEvacuate`) pins 2.29, so running instances
> stay running and Nova checks a chosen host. *Migrate Host* live-migrates, moving stopped
> instances cold, or migrates all cold. Both clippy and doc runs clean, 763 tests pass.
> **Browser** (test cloud): the list request returned 42 instances for one host and none for an
> unknown one; all six compute hosts were enabled and up, so neither menu item showed. *New
> Host* has a search box, here and in *Migrate Instance* and *Live Migrate Instance* (seen
> filtering six hosts in the latter). Nothing submitted. **Left:** open both dialogs on a disabled
> or down host, and run them on a host the user designates.

**Goal.** Move every instance off a compute host at once, as Horizon's *Admin › Hypervisors ›
Compute Host*: *Evacuate Host* when the host is down (rebuild its instances elsewhere) and
*Migrate Host* when its service is disabled (live or cold migrate them). Today an admin has to
migrate them one by one from Admin › Instances.

**Implementation.** Menu items beside *Enable* / *Disable Service* in `compute_service_items`
(`components/ops/admin_compute.rs`). The dialog lists the host's instances (server-side `host`
filter with `all_tenants`) as the destructive selection, offers a target host (default: the
scheduler's choice) and, for *Migrate Host*, live or cold. Send it as an `OsAction::Batch` of
per-instance actions, so it runs in the background with progress (item 87):
`ServerLiveMigrate` and `ServerMigrate` exist; add `ServerEvacuate` on
`compute::v2::server::evacuate_*`. Keep the requests bounded. Dry-run tests per microversion.

**Open questions.** Which evacuate microversion: 2.14 dropped `onSharedStorage`, 2.68 dropped
`force`, and from 2.95 evacuated instances are left stopped, which users would notice. Test
only on a host the user designates: evacuating a host that is really up can corrupt instances.

## 154. ✅ Network detail for admins: free IPs and DHCP agents

> ✅ **Done** (2026-12-13). The network page (`pages/details.rs`) shows admins *Used IPs* and *Free
> IPs* in *Subnets* (`NetworkDetail::ip_usage`, `GET network-ip-availabilities/{id}`, gated by
> `needs::IP_AVAILABILITY`; a failure is logged and leaves the columns out). A *DHCP Agents* tab
> (`NetworkDhcp`, `get_network_dhcp_agents`, `require_admin`) appears when
> `needs::DHCP_AGENTS` is met and the cloud lists a DHCP agent; it has *Add DHCP Agent* (only
> while an agent is left to add) and *Remove DHCP Agent* (`OsAction::NetworkAddDhcpAgent` /
> `NetworkRemoveDhcpAgent`, with dry-run tests and CLI preview). Members see neither and no
> extra call is made for them. Both clippy and doc runs clean, 755 tests pass. **Browser** (test
> cloud, OVN): as admin a network of three IPv4 subnets showed used and free counts (7 calls,
> 0.46 s, no console errors); as a member, neither columns nor tab (5 calls). Nothing submitted.
> **Not checked with data:** the DHCP tab and both dialogs, as OVN has no DHCP agent; they need
> an ML2/OVS cloud. The counts were not compared with Horizon's.

**Goal.** Horizon's admin network page shows how many IPs each subnet has left and which DHCP
agents serve the network, with *Add DHCP Agent* and *Remove DHCP Agent*. Moonlight only has the
agents' count in Admin › Networks.

**Implementation.** Admin › Networks links to `/project/networks/:id` (`NetworkDetailPage`,
`pages/details.rs`), so show both there for admins rather than adding a second page.
Free IPs: `network::v2::network_ip_availability::get`, a column in the *Subnets* tab, gated by
a `needs` constant on the `network-ip-availability` extension. DHCP agents: a tab listing
`network::v2::network::dhcp_agent::list`, loaded when opened, gated by `needs::DHCP_AGENTS`
and hidden when the cloud has no DHCP agent (OVN). Add and remove through
`network::v2::agent::dhcp_network::{create, delete}` as two `OsAction`s with dry-run tests.
ttcp-dev is OVN, so the agent part can't be checked with data there.

## 155. ✅ Load balancers: statistics, status tree and *Failover*

> ✅ **Done.** *Overview* has a *Statistics* card (`LoadBalancerDetail::stats`, `GET …/stats`,
> refreshed with the page; a failure is logged and leaves the card out). A *Status Tree* tab
> (`get_load_balancer_status`, `mapping::lb_status_tree`) loads `GET …/status` when opened.
> *Failover* (`OsAction::LoadBalancerFailover`, `PUT …/failover`) is in the row and header
> menus for admins, not while `PENDING_*`; it is `admin_only`, so the server checks the role
> too. For `provider = ovn` there is no card (nor its request) and no *Failover*. Tests: the
> dry-run request, both mappers and the menu.
>
> Checked on ttcp-dev with a temporary amphora load balancer in *pokemon*, deleted afterwards:
> the tree matched a member in error, the counters read 0 (no traffic was sent), and *Failover*
> showed only when scoped to *admin2*, not in *pokemon* (no `admin` role there). Spanish, dark,
> and the tree at 390px. The detail page took 13 calls in *pokemon*.
>
> Not verified: *Failover* was not submitted, and no OVN load balancer was tried (*Create Load
> Balancer* has no provider field), so hiding the card and *Failover* there rests on the OVN
> provider having no amphorae. The tree is Octavia's: a pool no listener uses is not in it.

**Goal.** See whether a load balancer is carrying traffic and which part of it is unhealthy, and
let an admin rebuild a broken one. Horizon's panel has none of these three as such; the
`openstack loadbalancer stats`, `status` and `failover` commands do.

**Implementation.** `load_balancer::v2::loadbalancer::{stats, status, failover}`. On
`pages/load_balancers.rs`: a statistics card (active and total connections, bytes in and out,
request errors), refreshed with the page, and a status view as a tree of listeners, pools,
members and health monitors with their operating status. *Failover* is an `OsAction` with a
dry-run test, a destructive dialog (traffic can be interrupted) and for admins only, Octavia's
default policy. The OVN provider doesn't support all three: check what it answers and hide
what fails for that provider.

## 156. Admin rescue for stuck resources

> ✅ **Done (2026-12-11).** Four `admin_only` actions, each with a dry-run test of the exact
> request: `ServerResetState { id, state }` → `POST servers/{id}/action`
> `{"os-resetState": {"state": …}}`, refused unless `active` or `error`
> (`model::SERVER_RESET_STATES`); `ServerForceDelete { id }` → `{"forceDelete": null}` (both
> raw through `nova_action`, `server/actions/admin.rs`); `VolumeForceDelete` and
> `SnapshotForceDelete` → `{"os-force_delete": {}}` (SDK `os_force_delete`,
> `server/actions/admin_volume.rs`). Menus: Admin › Instances ends with *Reset State* (a dialog
> with the state chips, the current one left out, and a yellow warning that only Nova's record
> changes; not `danger`, as another reset undoes it), offered even while a task runs but not on
> `DELETED` rows, and *Force Delete Instance* only on `SOFT_DELETED` ones (Nova refuses it for
> the rest: for a stuck instance the rescue is *Reset State*, then a plain delete). Admin ›
> Volumes and Snapshots end with *Force Delete Volume* / *Force Delete Volume Snapshot*
> (`admin_storage::force_delete_item`: confirm, red, warning that the back end may keep the
> data). Tests: the menus and the actions the dialogs build (`ops/admin_compute.rs`,
> `ops/admin_storage.rs`); both clippy runs clean, `cargo nextest run --features ssr` 745/745.
> Checked in the browser on ttcp-dev (admin2, dry-run, nothing submitted): *Reset State* on
> `keckleon`, *Force Delete Volume* on an attached volume, *Force Delete Volume Snapshot*.
> **Not checked:** *Force Delete Instance* in the browser (no soft-deleted instance), the
> Spanish texts in the browser, any real send. **Open:** Cinder may refuse `os-force_delete`
> on a volume that is still attached; if so, hide it for `in-use` volumes or say so in the
> warning.

**Goal.** Let an admin unstick instances, volumes and snapshots left in `error` or in a
transient state, without the CLI. Moonlight already has *Update Status* (reset status) for
volumes and snapshots; it lacks the instance equivalent and force delete.

**Implementation.** Admin dashboard only, each an `OsAction` with a dry-run test and a
destructive dialog that says what is skipped:

- Instances: *Reset State* (`compute::v2::server::os_reset_state`, `active` or `error`) and
  *Force Delete* (`server::force_delete`), in `admin_instance_items`
  (`components/ops/admin_compute.rs`). Nova's force delete is for soft-deleted or stuck
  instances; check when it helps over a plain delete.
- Volumes and snapshots: *Force Delete* (`block_storage::v3::volume::os_force_delete`,
  `snapshot::os_force_delete`), next to `reset_status_item` (`components/ops/admin_storage.rs`).

The dialogs must warn that these change the database record and can leave the real resource
behind on the hypervisor or storage backend. Backups have the same pair in item 90.

## 157. Alarm detail: a refresh button on the *History* tab

> ✅ **Done (2026-12-11).** `pages/alarms.rs`: `history_tab(rows, refresh)` gives its
> `DataTable` `on_refresh`, a callback running `data.refetch()` (alarm and history, so
> *Overview* keeps up); `tab` lives outside the `Transition`, so *History* stays selected. With
> no history the note `K::NoAlarmHistory` gets the same button beside it (`.empty-refresh`). The
> button is now `components::table::RefreshButton`, which `DataTable` uses too. No new request.
> Both clippy runs clean, `cargo nextest run --features ssr` 743/743. Checked in the browser on
> ttcp-dev: on `whismur-cpu-high-3`'s *History* the button refetched (header timing 0.25 s →
> 0.11 s, 2 API calls) and the tab stayed on *History*. **Not checked:** the empty-history note
> with its button (every alarm there has at least its *Created* entry).

**Goal.** On an alarm's page (`/project/alarms/{id}`), the *History* tab gets the same refresh
button the list views have (the icon button `DataTable` draws next to its filter), so watching
an alarm change state, while testing a threshold with load on an instance, needs no page
reload. The refresh re-reads the alarm too, so *Overview* (state, reason, *State since*) stays
in step, and the *History* tab stays selected afterwards. Asked by the user on 2026-12-11 while
troubleshooting an alarm that stopped evaluating.

**Implementation.** `pages/alarms.rs`: `AlarmDetailPage` already holds `data` (the
`get_alarm` resource) and the `tab` signal outside the `Transition`, so the selected tab
survives a refetch. Pass a callback into `history_tab` and give its `DataTable`
`on_refresh=move |_| data.refetch()` (the pattern of `pages/stacks.rs` and
`pages/identity.rs`; the button and its `K::Refresh` label are in `components/table.rs`). When
the history is empty, the tab shows `K::NoAlarmHistory` with no table: add a plain
`btn btn-icon` refresh button beside that note, or always render the `DataTable` with an empty
state, so the button is there either way. No new endpoint or `OsAction`: it re-runs
`GET v2/alarms/{id}` and `GET v2/alarms/{id}/history` (`server/fetch.rs`). Test in the browser
on the test cloud: the button refetches (the timing in the header changes) and the tab stays on
*History*.

## 158. Alarms: recreate on edit, for Aodh without the fix for bug #2173654

> ✅ **Done (2026-12-11).** The user chose to recreate instead of only warning. Setting
> `[alarming] recreate_on_edit` (env `MOONLIGHT_ALARM_RECREATE_ON_EDIT`, off by default, on in the
> local ttcp-dev `moonlight.conf`; to be turned off once Aodh has the fix) reaches the UI as
> `Capabilities::alarm_recreate_on_edit`. With it, *Edit Alarm* and *Enable Alarm* build
> `OsAction::AlarmRecreate { id, spec }`. That is `POST v2/alarms` with the form's spec (the
> old config plus the changes), then `DELETE v2/alarms/{id}`, in that order, so a refused create
> keeps the old alarm (`server/actions/alarm.rs`, `alarm_recreate`). *Disable Alarm* stays a PUT,
> since a disabled alarm isn't evaluated anyway. `Dialog::warning` (new, `components/dialog.rs`)
> shows a yellow alert on a wizard's first step only, with the one sentence the user kept
> (`i18n::alarm_recreate_warning`, both languages). `Removal` (`components/leave.rs`) sends
> the dialog to the new alarm's page when it ran from the old one's. CLI equivalent:
> `openstack alarm create …` then `openstack alarm delete <id>`. Tests: the dry-run request
> order and bodies, nothing sent for a blank ID or invalid spec, the warning and actions with
> the setting on and off, the redirect target, and settings parsing. Clippy passes on both
> builds, and nextest runs 736 of 736. Checked in the browser on ttcp-dev: the warning shows on
> step 1 of *Edit Alarm* with the alarm's ID and is gone on step 2. Nothing was saved, so the
> recreate itself has not run on the cloud yet. Mockup:
> <https://claude.ai/artifact/B1CFqZf4sAKeLNXqDs25Qo>. The original plan follows.

**Goal.** On Aodh releases without the fix for Launchpad bug #2173654, `PUT v2/alarms/{id}`
stores the alarm with `evaluate_timestamp` = NULL. The evaluator selects alarms with
`evaluate_timestamp < now - evaluation_interval/2`, which NULL never matches, so **an alarm
that is edited, enabled or disabled is never evaluated again**: no errors, no history, it
just drops out of the cycle. Found on ttcp-dev on 2026-12-11. `whismur-cpu-high` (`c49714af…`)
and `f83ceb2c…` froze at their first edit (disable, then adding a schedule); the never-edited
`whismur-cpu-high-2` (`dbdcc3ca…`) kept firing. The evaluator log showed the cycle's alarm
count drop from 3 to 2 at the edit. Moonlight's request is correct: the column is internal and
not in the API, so no body can set it. Upstream fixed both sides. In the API's `put`, it is
`data.evaluate_timestamp = alarm_in.evaluate_timestamp or now`. In the evaluator,
`_assigned_alarms` also selects NULL ones and fills them in. `PUT …/state` writes back the row
it read, so it does not cause the bug.

Recreating the alarm under the same ID is **not possible**: `AlarmsController.post` always
sets `data.alarm_id = uuidutils.generate_uuid()`, `put` takes the ID from the URL, and there is
no undelete. (A deleted alarm's history rows stay and `…/history` still serves them, but under
the old ID.) So Moonlight warns the user instead. The operator fix is upgrading or
backporting, or, to unstick alarms now,
`UPDATE alarm SET evaluate_timestamp = UTC_TIMESTAMP() WHERE evaluate_timestamp IS NULL;` in
the Aodh database. That holds until the next edit.

**Implementation.**

- Config: `[alarming] edit_stops_evaluation = false` (env `MOONLIGHT_ALARM_EDIT_STOPS_EVALUATION`)
  in `server/config.rs` beside `types`, documented in `moonlight.conf.example` and
  `CONFIGURATION.md`. A flag, because the Aodh release cannot be read from the API (the
  version document gives only `v2`). Off by default; set it on ttcp-dev's config.
- Carry it to the UI through `Capabilities`, like `alarm_types`.
- When on, *Edit Alarm* and *Enable*/*Disable Alarm* (`components/ops/alarms.rs`,
  `alarm_items`) show a warning in the dialog: this cloud's Aodh stops evaluating an alarm
  once it is changed. To change one and keep it working, delete it and create it again; it
  gets a new ID and its history stays under the old one. i18n in both languages.
- Optional, to decide with the user: a *Recreate with changes* path in *Edit Alarm* when the
  flag is on. It would run `AlarmCreate` with the edited spec, then `AlarmDelete` of the old
  alarm, as two `OsAction`s, create first so a failure loses nothing, and land on the new
  alarm's page. Open question: whether the old alarm should be kept disabled instead of
  deleted, so its history stays reachable from the list.
- Tests: config parsing; that the warning shows only with the flag; and, if the recreate path is
  built, a dry-run test with the exact POST and DELETE requests and their order.

## 159. Prometheus alarms: a *Query wizard* beside the raw PromQL editor

> 🔗 **Issue:** [#42]
>
> ✅ **Done (2026-12-11).** Layout approved by the user on a clickable mockup first (kept outside
> the repo; the only change asked was the Spanish *Consulta* in place of *Consulta en bruto*).
> **Model:** `model/promql.rs`: `PromWizard { metric, scope, combine, window_min }` with
> `PromMetric` (the six Ceilometer metrics: name, counter or gauge, scale, unit), `PromScope`
> (`Instances(ids)` → `resource="…"` or `resource=~"a|b"`; `Project(id)` → `project="…"`),
> `PromCombine` (avg, max, min, sum, only with more than one value) and `PROM_WINDOWS` (1, 5, 10,
> 15 min, only for counters). `to_query` quotes label values and escapes regex characters;
> `parse` reads back only what `to_query` writes (plain IDs, listed windows, the right scale,
> an aggregation exactly when there are several values), anything else stays raw; `unit_of`
> gives the threshold's unit. **Dialog:** `Kind::PromqlWizard` (`Field::promql`), rendered by
> `components/promql_wizard.rs`; its value is the query, so `alarm_dialog`'s submit, `AlarmSpec`
> and the requests are unchanged. A *Wizard* | *Raw query* switch on the label's row
> (`.promql-field`); a new alarm opens on the wizard, an edited one on the wizard when `parse`
> reads its query, otherwise on the raw box with a notice. *Edit as raw query* copies the query
> across; going back from a query the wizard can't read asks *Replace it* / *Keep the raw query*.
> Metric chips with their unit; *Chosen instances* (a filtered checklist of `ChoiceSet::Servers`,
> loaded through `all_sets`; IDs the alarm had that are gone stay as rows labelled by ID) or
> *All instances of the project* (the session's project ID, new `Dialogs::project` /
> `dialog::project_id()`); *Combine* greyed with one instance, *Over* greyed for memory; a
> preview of the query and a line saying what it measures (`promql_wizard::meaning`). The
> *Threshold* box shows the metric's unit (`Field::unit_from`, `ops::alarms::threshold_unit`),
> none for a query the wizard can't read. CPU stays "% of one vCPU" (per-flavor normalisation
> not done). Tests: the model (every metric × scope × combine × window round-trips, hand-written
> queries return `None`, escaping, units), the meaning line in both languages, and a
> wizard-built query reaching `AlarmCreate`'s `prometheus_rule` with the threshold unit
> (`ops/alarms.rs`). Both clippy runs clean, `cargo nextest run --features ssr` 743/743. Checked
> in the browser on ttcp-dev, dry-run, nothing submitted: create (two instances, memory →
> `avg(…resource=~…)` and `MB`; the whole project; back to the chosen ones; *Edit as raw
> query*; a hand-written query → the warning and no unit), *Edit Alarm* of `whismur-cpu-high-3`
> (opens on the wizard with its instance ticked and `%`), Spanish and light, English and dark.
> **Not checked:** that the disk and network metric names exist in ttcp-dev's Prometheus (the
> CPU one does: its alarms reach *Alarm*). Still open: a metric list read from Prometheus
> (needs a `prometheus_url` setting) and CPU % of all the instance's vCPUs.

**Goal.** Today the *Condition* step of *Create Alarm* / *Edit Alarm* gives `prometheus` alarms
one raw PromQL box (`promql`), with the metric names, units and examples only in its (i)
tooltip (`TipPromql`). Writing `rate(ceilometer_cpu{resource="<ID>"}[5m]) / 10000000` by hand
means knowing PromQL, Ceilometer's metric names, which ones are counters and their units.
Add a *Query wizard* next to the raw editor: the user picks what to watch, and the wizard
writes the query. Horizon has no alarm panel, so there is nothing to copy.

What the user sees, on the `prometheus` type only:

- A two-way switch above the box: *Wizard* | *Raw query*. A new alarm opens on *Wizard*; an
  edited alarm opens on *Raw query* unless its query parses back into the wizard (below).
- The wizard's fields: **What** (a metric from a known list, by meaning: *CPU usage (%)*,
  *Memory used (MB)*, *Disk read / write (bytes/s)*, *Network in / out (bytes/s)*);
  **Which instances** (one or several of the project's instances, picked by name, or *all
  instances of the project*); **Combine** (when more than one: average, maximum, minimum,
  sum); **Over** (the rate window for counters: 1, 5, 10, 15 minutes). The threshold's unit
  follows the metric (a suffix on the *Threshold* box: `%`, `MB`, `B/s`).
- A read-only preview of the generated PromQL, always visible, with an *Edit as raw query*
  link that copies it into the raw box and switches to it. Switching back from a hand-edited
  query that the wizard cannot read warns that the wizard will replace it.

**Implementation.**

- Pure logic in a new `model/promql.rs`: a `PromWizard { metric, resources: Vec<String>,
  all_project: bool, combine, window_min }` with `to_query()` and `parse(&str) ->
  Option<PromWizard>` (only the shapes `to_query` writes; anything else stays raw). A static
  table of Ceilometer metrics: Prometheus name, counter or gauge, unit, the scale that turns it
  into the shown unit (CPU: `rate(ceilometer_cpu…[w]) / 10000000` gives % of one vCPU), label
  for both languages. Labels as in `TipPromql`: `resource` (ID) and `project`; several IDs as
  `resource=~"id1|id2"`, the whole project as `project="<project ID>"`. IDs are UUIDs, but
  escape regex and quote characters anyway. Tests: each metric × one / several / project,
  the round trip `parse(to_query(w)) == w`, and that hand-written queries return `None`.
- Dialog: a new `Kind::PromqlWizard` in `components/dialog.rs`, rendered by a component in a
  new `components/promql_wizard.rs` (like `Kind::TimeWindows` / `time_windows::TimeWindows`),
  whose value is the final PromQL string, so `alarm_dialog`'s submit
  (`components/ops/alarms.rs`, `"prometheus" => v.get("promql")`) and `AlarmSpec::body` stay
  as they are. It replaces the `Field::area("promql", …)` there and contains the raw textarea
  as its second mode, keeping `PromqlHelp` and `TipPromql`. Instances from
  `ChoiceSet::Servers` (name, ID); the project ID from the session.
- Threshold suffix: the threshold field reads the wizard's metric (a `when`-style dependency or
  a suffix computed from the `promql` value); for raw queries no suffix.
- No new request and no `OsAction`: the alarm is still sent by `AlarmCreate` / `AlarmUpdate` /
  `AlarmRecreate`; extend their dialog tests with a wizard-built query.
- i18n for every label, metric name and unit, both languages. Check in the browser on
  ttcp-dev (dry-run, dialog opened, never submitted), English and Spanish, light and dark.

**Open questions.**

- Whether the metric list should come from the cloud's Prometheus
  (`GET /api/v1/label/__name__/values`) instead of a static table. Prometheus is usually not in
  the Keystone catalog and Aodh does not proxy it, so it would need a new setting
  (`[alarming] prometheus_url`, with its own auth); the static table is the first step.
- Whether the item 79 note's doubt still holds: that `ceilometer_cpu` and friends are the names
  in ttcp-dev's Prometheus (check before fixing the table; RHOSO may prefix differently).
- Whether to offer per-flavor normalisation (CPU % of all the instance's vCPUs, which needs the
  flavor's `vcpus`) or keep "% of one vCPU" as the tooltip says today.

## 160. *Add Interface* to a router by an existing port

> ✅ **Done** (2026-12-11). `add_interface_dialog`
> (`src/components/ops/routers.rs`) starts with *Connect by* (`by`, radio chips *Subnet* /
> *Existing port*, footnote `K::ConnectByHelp`). *Subnet*: the fields of item 138, the select
> now `.searchable()`. *Existing port*: `Field::pick("port", …)` with `Look::List` over the new
> `ChoiceSet::RouterPorts` (`mapping::router_port_choices`: free ports, cells Name, Network,
> IP Address, Admin State, Status, columns in `pick::columns`), (i) `K::TipRouterPort`. Greyed
> with the reason by `Dialog::block` → `router_port_issue`: no fixed IP (`K::PortNoFixedIp`), or
> a subnet the router already has an interface on (`K::RouterOnSubnet`). The router's interfaces
> come from a hidden fixed field `ifaces` over `Source::Of(ChoiceSet::RouterInterfaces, router)`
> (`mapping::router_interface_choices`: `network:router_interface*` and
> `ha_router_replicated_interface` ports, first cell the router). Subnets travel in the new
> `Choice::refs` (`#[serde(default)]`, never shown). Action `OsAction::RouterAddPort { id,
> port_id }` → `router::router_add_port`, one `PUT …/add_router_interface` with `port_id` (the
> `PUT` is now `add_port`, shared with `router_add_interface`), 409 reworded by `in_use`; CLI
> `openstack router add port <router> <port>`. Settled: greyed rather than hidden (the approved
> mockup); the project's ports only (Admin › Routers has no *Add Interface*); no reverse action
> from *Network › Ports*. Not checked by the UI: overlapping CIDRs and two IPv6 ports on one
> network (Neutron's 400 says why). Tests: the dry-run body, the CLI line, both mappings, the
> dialog's two actions and `router_port_issue`; 748 of 748 pass, both clippy runs clean.
> Browser (test cloud, project *pokemon*, dark theme; dialogs opened, never submitted):
> from the router list menu and from the detail's *Interfaces* tab the dialog shows *Connect by*
> with *Subnet* (the select preselects the first subnet, as before) and *Existing port*. The
> port list showed the project's one free port (`transit-port-1`, network `route-1`,
> `192.168.1.227`): on `poke-gw-1`, which has an interface on that subnet (seen in its
> *Interfaces* tab), the row is greyed with "The router already has an interface on this port's
> subnet."; on `poke-gw-4` (no interface) it has no reason and picking it enables *Add
> Interface*. Spanish and the light theme were checked by the user (2026-12-11), who
> accepted the counter ("1 available" also counts greyed rows, from the shared `PickList`).
> **Not checked:** 375 px (the shared browser window cannot be resized); a port without a fixed
> IP (none on the test cloud: that greyed row is only unit-tested); a real send (writes are on
> in `moonlight.conf`, so none was made).

**Goal.** Connect a router to a network through a port that already exists (one made with
*Create Port*, with a chosen IP, MAC or name), as `openstack router add port` does. Today
*Add Interface* takes a subnet (and, since item 138, an optional IP), and Neutron creates the
port. Horizon's *Add Interface* has no port option (subnet and *IP Address* only), so this goes
beyond parity. The dialog gets a first field *Connect by* with two radio chips, *Subnet*
(today's fields, unchanged) and *Existing port*: a searchable list of the project's free ports,
one radio per row (Name, Network, IP Address, Admin State, Status), rows Neutron would refuse
greyed with the reason, and an empty state pointing to *Network › Ports* when there are none.

Mockup approved by the user (2026-12-11), with one change made in it: the *Subnet* selector is
the app's combo with its search box (`.searchable()`), filtering by network, CIDR, name or ID
part. Made-up data: `new-branding/mockup/router-interface.html`
(git-ignored; `git add -f`). To view it, copy it to `target/site/mockup/` and open
`http://localhost:3000/mockup/router-interface.html`; the buttons at the top right switch light
and dark and an empty port list.

**Implementation.**

- Same pattern as the instance's *Attach Interface* (`attach_interface_dialog`,
  `src/components/ops/instances.rs:683`): a `by` field (`subnet` / `port`, shown as radio chips
  per AGENTS.md *Lay out a multi-step wizard*), `.when("by", …)` on the subnet, IP and port
  fields, and `.searchable()` on the `subnet` select (as approved; a project with many
  subnets otherwise gets a box only from `select::SEARCH_FROM` options). In
  `add_interface_dialog` (`src/components/ops/routers.rs:38`), opened from the router
  menu (`router_items`) and the router detail's *Interfaces* tab (`src/pages/details.rs:603`).
- The port list: `Field::select("port", …)` with `Look::List` over a new
  `Source::Of(ChoiceSet::RouterPorts, router_id)`, or `ChoiceSet::FreePorts` as it is
  (`fetch.rs:4628`, `mapping::free_port_choices`: no `device_id`, no `device_owner`; cells Name,
  IP, Admin State, Status, columns in `components/pick.rs:79`). A router-specific set would add
  the network name and know the router's interfaces (ports with `device_id` = the router), to
  grey out a port without fixed IPs and a second IPv4 port on a network the router is already
  on, the two refusals Neutron gives (`add_router_interface` by port).
- Action: a new `OsAction::RouterAddPort { id, port_id }` (`src/model/action.rs`, next to
  `RouterAddInterface`, rather than making its `subnet_id` optional and breaking older JSON),
  `PUT /v2.0/routers/{id}/add_router_interface` with `port_id`, the SDK's
  `router::add_router_interface` builder as in `router_add_interface`
  (`src/server/actions/router.rs:133`, which already sends `port_id` after creating its port:
  factor that `PUT` out). Wire it in `server/actions/mod.rs` (dispatch, description, gating
  as `RouterAddInterface`), the CLI equivalent in `model/cli.rs`
  (`openstack router add port <router> <port>`), and `in_use` for its 409.
- Tests: the dry-run JSON of `RouterAddPort`, the dialog building either action from `by`,
  `free_port_choices` (or the new mapping) with the greyed rows, the CLI line. i18n for
  *Connect by*, *Existing port*, the help lines, the (i) and the empty state, both languages.
- Browser: the dev server with `moonlight.conf`, dry-run, the dialog opened from the menu and
  the *Interfaces* tab, not submitted; 375 px and dark theme.

**Open questions.**

- Grey out the ports Neutron would refuse (needs the router-specific set) or just leave them
  out; the mockup greys them, so the user sees why a port they made is not offered.
- Admins: only the project's ports, as `FreePorts`, or every project's under *Admin › Routers*.
- Whether *Network › Ports* should get the reverse action (*Attach to router* from a port's
  menu); not in this item.

## 161. *Edit Subnet*: gateway, allocation pools and host routes

> ✅ **Done.** `components/ops/networks.rs::edit_subnet_dialog`, filled from `SubnetRow` (pools and
> routes are now `(a, b)` pairs, formatted by the detail page). The name, DHCP and DNS servers are
> always sent; `gateway_ip` (`Some("")` = `null`), `allocation_pools` and `host_routes` only when
> edited, and an emptied box sends `[]`. A gateway left enabled needs an address. Dry-run tests
> assert the exact `PUT` bodies and refuse a bad pool or route. `SubnetUpdate` had no CLI
> equivalent before and still has none.
>
> Checked in the browser on the test cloud (dialog opened and filled, nothing sent). **Not tried:**
> a real update, so Neutron's answer to a new gateway or emptied lists is unverified.

**Goal.** *Edit Subnet* changes only the name, *Enable DHCP* and the DNS servers. Horizon's also
changes the gateway IP (or disables the gateway), the allocation pools and the host routes, which
today need the CLI. Offer all of them, filled with the subnet's current values, on the row menu and
on the subnet detail page. Network address and IP version stay fixed, as in Neutron.

**Implementation.**

- `OsAction::SubnetUpdate` (`model/action.rs`) gains `gateway_ip` (`None` = unchanged, `Some("")` =
  no gateway, as in `SubnetSpec`), `allocation_pools` and `host_routes`. Send only what changed, or
  always send the two lists as the DNS servers are today (an empty list clears them): decide per
  field, since Neutron refuses to change a gateway whose address a port is using.
- `server/actions/network.rs`: `network::v2::subnet::set` has `gateway_ip`, `allocation_pools` and
  `host_routes`. Reuse `create_subnet`'s gateway handling and `model::validate_route`.
- `components/ops/networks.rs::subnet_menu`: the dialog gets *Gateway IP*, *Disable Gateway*,
  *Allocation Pools* and *Host Routes*, parsed as `subnet_spec` does. `SubnetRow` must carry the
  current values; check what `mapping` already reads.
- Tests: exact `PUT` bodies (gateway changed, gateway removed, lists cleared, nothing but the
  name), bad pool or route refused.
- Out of scope: *Edit* on the *Subnets* tab of another project's network (admin), a separate row in
  `FEATURES.md`.

## 162. Security group rules: rule templates and other IP protocols

> ✅ **Done.** `components/ops/security_groups.rs`: a *Rule* select, *Custom* first, then Horizon's
> 17 default templates (its *DNS* is TCP 53), a fixed list, not a setting. A template sends its
> protocol and ports and hides those fields; *Direction* stays the user's choice. *Custom* adds
> *Other*, a number 0-255 or a protocol name Neutron knows; ports are refused for a protocol
> without them. `OsAction::RuleCreate` and the server are unchanged. Tests cover the templates, the
> accepted names and numbers, and the port check.
>
> Checked in the browser on the test cloud (nothing sent). **Not tried:** creating a rule.

**Goal.** *Add Rule* asks for direction, ether type, protocol (TCP, UDP, ICMP or any) and ports.
Horizon's also has (1) a *Rule* list of templates (*SSH*, *HTTP*, *HTTPS*, *RDP*, *DNS*, *All
TCP*, *All UDP*, *All ICMP*, and the *Custom* ones) that fill protocol, ports and direction, and
(2) *Other Protocol*, an IP protocol number or name (VRRP = 112, ESP, GRE), which Moonlight can't
create at all.

**Implementation.**

- `components/ops/security_groups.rs::add_rule_dialog`: a *Rule* select, first option *Custom*
  (today's form), the others hiding protocol and ports (`Field.when`); the submit closure turns a
  template into the `RuleSpec`, so `OsAction::RuleCreate` and the server stay as they are. Keep
  the template table pure and test it.
- Protocol: add *Other* to the select with a text field shown for it. `create_rule` passes
  `protocol` through as a string already; check in the dialog that it is 0-255 or a name Neutron
  knows, and that ports are not sent with a protocol that has none.
- Horizon reads its template list from `SECURITY_GROUP_RULES`. Open question: fixed list, or a
  `moonlight.conf` setting (then `CONFIGURATION.md` and `moonlight.conf.example`). Proposal: fixed.
- Fix `add_rule_dialog`'s doc comment if it still says Moonlight has no templates.
- Out of scope: separate *ICMP Type* / *Code* fields (they share the port fields; the user's
  choice to keep the port fields visible stands).

## 163. *Launch Instance*: create or import a key pair inside the wizard

> ✅ **Done.** `Field::creator(label, dialog)` puts buttons over a picking field; the dialog opens
> over the current one (`Dialogs.over`), which stays mounted and `inert`, so the wizard keeps its
> values. After a real write, `OsAction::created_choice` names the set to read again and the value
> to pick; in dry-run the result says nothing was created. The *Key Pair* step, also from *Launch*
> on an image, volume or snapshot, has *Create Key Pair* and *Import Public Key*. The private key
> download is the usual result dialog, over the wizard.
>
> Checked in the browser on the test cloud with `run_action` answered by a script in the page, so
> no key pair was created: dry-run note, new name picked, step and instance name kept, Escape
> closing only the top dialog, 390px. **Not tried:** a real creation and its key download.

**Goal.** The *Key Pair* step only picks an existing key pair. Horizon's has *Create Key Pair* and
*Import Key Pair* there, so someone without a key doesn't have to leave the wizard and start again.
The new key pair comes back selected, and the other steps keep their values. A generated private
key is shown once, with its download, before the wizard goes on.

**Implementation.**

- `components/dialog.rs`: `Dialogs::open` replaces the open dialog, so opening
  `generate_keypair_dialog` from the wizard would lose its values. The engine needs either a
  dialog stacked over the current one or a sub-form inside the step; choose it first, as it is
  most of the work.
- Reuse `OsAction::KeyPairGenerate` / `KeyPairImport` and the result dialog's secret download
  (`SecretKind::PrivateKey`); then refetch `ChoiceSet::KeyPairs` and select the new name.
- `components/ops/instances.rs`: the two buttons on the `key_name` step, also for *Launch* from an
  image, volume or snapshot.
- Dry-run: nothing is created, so nothing new can be selected; say so instead of selecting it.
- Tests: the step offers both, the chosen name survives, the wizard's other values are untouched.

## 164. ✅ Small fields Horizon has and Moonlight lacks

> ✅ **Done** (2026-12-14). All six fields, each optional in its `OsAction` with a dry-run test of
> the body. Edit, Resize and Rebuild send *Description* and *Disk Partition* only when changed, and
> *Edit Volume* sends `os-set_bootable` only when the switch changed, so leaving them alone changes
> nothing. `Instance` now carries `description` (moved from `InstanceDetail`) and
> `manual_disk_partition`, which prefill the dialogs. *Description* is gated by
> `needs::SERVER_DESCRIPTION` (compute 2.19; a rename alone still sends the 2.1 body). At the
> user's request, *MTU* in Project's *Create Network* is for admins only (hidden, and refused by
> `run_action`), and DNS names and domains (the dialog, both Floating IPs tables and the detail
> page) need the new `dns` plugin (Designate) besides `dns-integration`. The CLI equivalents gained
> `--description`, `--mtu` (Admin's lacked it too), `--dns-domain` and `--dns-name`; `openstack`
> has no option for *Disk Partition*. Admin's *Allocate IP* got no DNS fields: Horizon's admin
> form was not available to check.
> Also here, at the user's request: the section pages' cards moved when a count pill arrived,
> because its placeholder made the footer 29.75px tall against 28px (`.card-count` is now flex).
> That placeholder was also invisible (the card's own colour in dark mode): it now shimmers, and
> cards with nothing to count have none (`has_count`, `pages/section.rs`). On a full load the
> counts also held back the whole page until the last one arrived; each now has its own
> `Suspense` (measured: cards at 0.1s, pills at 3.0s, 266px throughout).
> Both clippy and doc runs clean, 769 tests pass. **Browser** (test cloud): the footer and card
> heights match while loading and loaded; *Edit*, *Resize* and *Rebuild Instance*, *Edit Volume*,
> *Create Network* and *Allocate IP* show the fields; nothing submitted. Later, as admin, without
> the `dns` plugin: no DNS field or column, *MTU* shown. **Not seen:** *MTU* hidden for a member
> (tests cover the server's refusal), Spanish, light mode, a phone, a cloud below compute 2.19 or
> without `dns-integration`, and no real write.

**Goal.** Add the fields that exist in Horizon's dialogs and not in Moonlight's:

1. *Edit Instance*: *Description* (compute 2.19).
2. *Edit Volume*: *Bootable*.
3. Project *Create Network*: *MTU* (Admin's already has it).
4. *Allocate IP To Project*: *DNS Domain* and *DNS Name*.
5. *Resize Instance*: *Disk Partition*.
6. *Rebuild Instance*: *Disk Partition* and *Description*.

**Implementation.** One slice per resource; each field is optional in its `OsAction`
(`#[serde(default)]`, `None` = not sent) with a dry-run test of the exact body.

- Instance: `ServerUpdate`, `ServerResize`, `ServerRebuild` (`components/ops/instances.rs`,
  `server/actions/compute.rs`). `rebuild_294` has `description` and `os_dcf_disk_config`,
  `resize` has `os_dcf_disk_config`; reuse the launch wizard's *Automatic* / *Manual* choice.
  Prefill the description and gate it by microversion.
- Volume: `VolumeUpdate` (`components/ops/volumes.rs`, `server/actions/block_storage.rs`). Bootable
  is a separate action, `volume::os_set_bootable`, sent only when the box changed.
- Network: `NetworkCreate` gains `mtu`, as `AdminNetworkSpec::mtu`; gate it the same way.
- Floating IP: `FloatingIpAllocate` (`components/ops/floating_ips.rs`), `dns_domain` and
  `dns_name` of `floatingip::create`, shown under `needs::DNS` (`dns-integration`). Admin's
  *Allocate IP* too if Horizon's has them.
- Not included: *Key Type* (SSH / X509) on *Create Key Pair*. Item 51 kept it SSH-only by the
  user's choice; reopen only if the user reverses that.

## 165. ✅ Pills for instance power state and network and router admin state

> ✅ **Done** (2026-12-13). `power_state_pill` and `admin_state_pill` (`pages/lists.rs`, tones in
> `power_tone` / `admin_tone` with a unit test) replace the text in the Instances, Networks and
> Routers lists of Project and Admin and on their detail pages; ports, trunks, load balancers and
> firewall groups stay as text. Both clippy and doc runs clean, 756 tests pass. **Browser** (test
> cloud, member project): *Running* and *UP* pills in the three Project lists and on the network
> and router pages, *Running* on an instance's page; no write. Later, as admin,
> Admin › Instances showed them too. **Not seen:** Admin's Networks and Routers, and any tone
> but `ok`, as every row shown was running or up.

**Goal.** In the Instances, Networks and Routers lists, *Status* is a coloured pill while the
column beside it is plain text: *Power State* on instances, *Admin State* on networks and routers.
Show those two as pills in the same style as *Status* (dot and translated word), so a stopped
instance or a disabled network stands out. Horizon shows plain text.

**Implementation.** Both columns use `widgets::Pill`; no new CSS, no new requests, no writes.

- A `power_state_pill` and an `admin_state_pill` beside `status_pill` (`pages/lists.rs`), keeping
  the current words (`i18n::power_state`, `K::AdminUp` / `K::AdminDown`).
- Tones, following `Tone::server`: *Running* `Ok`; *Shut Down* and *No State* `Off`; *Paused* and
  *Suspended* `Info`; *Crashed* `Err`. Admin state: *UP* `Ok`, *DOWN* `Off`.
- Instances: the column in `pages/instances.rs` (Project) and `pages/admin.rs` (Admin), and the
  *Power State* row of `pages/instance_detail.rs`.
- Networks and routers: the columns in `pages/lists.rs` and `pages/admin.rs`, and the *Overview*
  card of each detail page (`pages/details.rs`).
- Leave `admin_state` (text) for the other users: ports, trunks, load balancers and firewall
  groups. A pure function from value to tone takes the unit test.

**Open question.** "Admin statuses" is read here as these state columns, in both the Project and the
Admin lists. Ports, trunks, load balancers and firewall groups also have *Admin State* and are left
as text unless the user asks.

## 166. ✅ Row actions as Mística icon buttons

> ✅ **Done** (2026-12-13). The user chose layout *A* of the mockup
> (`new-branding/mockup/row-actions.html`, git-ignored), with ⋮ listing **every** action, those
> shown as icons too. Every table changed; page headers, bulk toolbars and the instance page's
> volume lines keep the split button, now `SplitActions`. `RowActions` (`components/dialog.rs`)
> draws an icon for the first item and one for *Edit* (`row_icons::quick`), then the menu, also
> on rows with one action. Icons come from the label (`components/row_icons.rs`), with a bin for
> an unlisted destructive entry and a cog for any other; tests cover the choice of icons, every
> main instance action and one icon per label in both languages. Both clippy and doc runs clean,
> 759 tests pass. **Browser** (test cloud): Instances shows camera and pencil with 20 entries in
> ⋮, Volumes rocket and pencil, or pencil alone; *Edit Volume* opened from its icon and was
> cancelled; no console warnings. Admin › Instances showed camera and pencil on its 50 rows.
> **Not seen:** Admin's other tables, a 390px phone, writes off and the hover tooltips.

**Goal.** A row's actions are a split button: the first action written out in a pill, the rest
behind a caret. On Instances, Volumes and other lists with long menus the pill is wide and its
text changes from row to row. Replace it with Mística's table actions: two or three bare icon
buttons (32 px, 20 px icon), the last one a ⋮ menu with everything else.

**Implementation.** Mockup first, build once the user picks a layout.

- One component draws every row's actions: `RowActions` (`components/dialog.rs`), used by the
  lists' `actions_col`, by the tables of the detail pages and by `DetailHeader`
  (`pages/details.rs`), so it needs a table variant. `MenuItem` gains an optional icon
  (paths in `components/mistica_icons.rs`, from `Telefonica/mistica-icons`, light variant).
- Proposed layout (*A* in the mockup): the main action (today's first item), *Edit*, then ⋮ with
  the rest in today's order. Alternatives: *B*, the main action, *Delete* and ⋮; *C*, the main
  action and ⋮. A row with two actions or fewer shows both as icons and no menu.
- The main action changes with the row's state (*Create Snapshot* or *Start Instance*, `allowed()`
  in `components/ops/mod.rs`), so each action that can come first needs its own icon. Keep a
  unit test that fails when one of them has none.
- Each icon has the action's name as `aria-label` and as a tooltip that also shows on keyboard
  focus. With `[writes] mode = off` the buttons stay disabled and say why, as now. Destructive
  icons turn red on hover and keep their confirmation.
- 40 px targets below 760px. `place_menu` positions the ⋮ menu as it does today.
- Update the actions-column rule in `AGENTS.md` §7, which describes the split button.

**Open questions.** Which layout. Whether every table changes (recommended: they share the
component, and two styles of actions would be confusing) or only those with long menus. Whether
the detail pages' header buttons change too (proposed: no, there is room for words there).

## 167. ✅ Volume snapshot detail: metadata and messages

> ✅ **Done.** `get_snapshot` returns `SnapshotDetail` (the snapshot and its messages);
> `MessagesSection` (`pages/details.rs`) is shared with the volume detail page, and
> `fetch::messages_about` reads the messages for both (volume API 3.3).

**Goal.** Horizon's snapshot detail shows the snapshot's metadata and a *Messages* tab; ours
showed neither.

## 168. Overview hour totals above 99,999,999 in powers of ten

> ✅ **Done.** `i18n::power_of_ten` (`None` up to 99,999,999) is used by `UsageTotals`, with the
> full grouped figure in a `title`, and by the three hour columns of Admin's table (`hours_cell`).
> The requested `x.xxxx × 10^n` form was kept (scientific notation, not engineering). The CSVs
> and Project's per-instance table don't change. Test
> `power_of_ten_starts_above_eight_digits`. Checked on the test cloud: Admin's totals in both
> languages and, over a year, its table cells.

**Goal.** On the Overview pages of Project and Admin, the hour-based figures (*VCPU-Hours*,
*GB-Hours*, *RAM-Hours*) grow long enough to be hard to read, RAM-Hours first since it counts
MB. Above 99,999,999, show them as `x.xxxx × 10^n`, with a superscript exponent: `123456789.12`
reads `1.2346 × 10⁸` in English and `1,2346 × 10⁸` in Spanish. Up to that value they stay as
today (grouped by thousands, two decimals, roadmap 86). Horizon prints the plain number.

**Implementation.**

- `i18n.rs`: a pure function beside `grouped` (e.g. `hours(lang, v)`) that returns `grouped(lang,
  v, 2)` up to `99_999_999.0` and the power-of-ten form above it, with four decimals in the
  mantissa and the language's decimal separator. Take mantissa and exponent from one rounding
  (Rust's `format!("{v:.4e}")` does), so `999_999_999.0` gives `1.0000 × 10⁹`, never
  `10.0000 × 10⁸`. Return the exponent as Unicode superscripts, so it also works where a cell is
  a plain `String`.
- `pages/overview.rs::UsageTotals`, shared by both Overviews: the three entries of `hours` use
  it, inside their reactive closures. *Active Instances* and *Active RAM* don't change.
- `pages/admin.rs::usage_columns`: *VCPU Hours*, *Disk GB Hours* and *Memory MB Hours* use it
  too. `sort_num` keeps sorting by the raw value.
- Consider a `title` with the full grouped value on the totals, since four decimals drop digits.
- The CSVs (`model/usage.rs`) stay plain.
- Tests next to `grouped_splits_thousands_by_language`: `99_999_999.0` (still plain),
  `100_000_000.0`, `123_456_789.12` in both languages, and `999_999_999.0`.

**Open questions.**

- The requested format, `x.xxxx × 10^n`, is *scientific* notation. Strict *engineering* notation
  keeps the exponent a multiple of 3 (`123.4568 × 10⁶`). This item follows the format; confirm
  before building.
- The per-instance table of Project's *Usage Summary* is left alone: one instance's hours do not
  reach the threshold in a month.

## 169. *Console* and *View Log* shortcuts in the instance actions menu

> ✅ **Done.** `components/ops/instances.rs::insert_view_links` adds the two links after *Edit
> Port Security Groups* (Admin and busy instances: after *Edit Instance*), with `[console]
> enabled`, *Console* only when `ACTIVE`, neither when (soft-)deleted. The instance page takes its
> tab from `?tab=` (`log`, `console`, `interfaces`, `actions`), and picking a tab replaces the
> URL; a menu link now closes its menu. Two fixes came with it: the layout sets `dialogs.prefs`
> before the outlet renders (as capabilities), so the server render knows `[console]`, and *Log*
> and *Console* render only in the browser, because a direct `?tab=log` panicked on hydration.
> Tests `console_and_log_shortcuts_follow_what_the_tabs_accept` and `the_query_names_the_tab`.
> Checked on the test cloud: Project and Admin menus, links from the list and from the page
> already open, and direct URLs.

**Goal.** Reaching an instance's console or log takes two steps today: open the instance, then
its tab. Add *Console* and *View Log* to the actions menu of *Instances*, as Horizon has them
in the row's dropdown; each opens the instance's page on that tab. After *Edit Port Security
Groups*, in Horizon's order, in Project and in Admin.

**Implementation.** Links only: no new request, no `OsAction`, no write.

- `components/ops/instances.rs::instance_items`: two `MenuItem::link`s to
  `/project/instances/{id}?tab=console` and `?tab=log`. Admin's menu is built apart
  (`components/ops/admin_compute.rs`, the `instance_item` loop) and needs them too; its rows
  already open the same detail page (`pages/admin.rs`).
- Gating, matching what the tabs themselves accept (`DetailBody`, `pages/instance_detail.rs`):
  both only with `prefs().console.enabled`; *Console* only for an `ACTIVE` instance; neither for
  a deleted one. A link stays enabled with writes off or in dry-run, where the tab explains why
  it has nothing to show.
- `pages/instance_detail.rs`: the page does not read `?tab=` yet. Take the tab from the query, as
  `pages/floating_ip.rs` does with `?tab=forwarding`, but keep following it: the detail header
  uses the same menu, so the link may point at the page already open, which does not mount it
  again. Choosing a tab should update the query too, or following *View Log* a second time
  after switching tabs would change nothing.
- Neither entry is ever first, so `components/row_icons.rs` needs no icon. Check that the menu
  closes after following a link to the page already open.
- Tests in `components/ops/instances.rs`: the entries and their `href`s for an `ACTIVE`
  instance, no *Console* for a `SHUTOFF` one, neither with the console off.
- `FEATURES.md`: *Console shortcut* and *View Log shortcut* become ✅.

## 170. Instance *Log* tab: Mística's *Counter* for the number of lines

> ✅ **Done.** `LogTab` uses `controls::Counter` (min 1, max `u32::MAX`); only *Go* and Enter in
> the number ask for the log. An emptied field means 1 line, no longer `[console] log_length`.
> Checked on the test cloud: stepping, holding and Enter on a button send nothing; Enter in the
> number sends one request; 390px without sideways overflow.

**Goal.** The *Log Length* of an instance's *Log* tab is the browser's plain number input. Use
Mística's *Counter* instead, as the dialogs do: a number that can be typed, with − and + buttons
on its sides. Horizon has a plain input too.

**Implementation.** One control; no new request, no write.

- `pages/instance_detail.rs::LogTab`: replace `<input id="log-length" type="number">` with
  `components::controls::Counter` (`id="log-length"`, so the label stays tied to it), `min` 1,
  fed by the `input` signal. It already repeats while a button is held, speeding up and then
  moving in tens. `invalid` and `described` are `None`.
- The buttons change the number only; the log is still asked for by *Go* or Enter. Each request
  is a `POST` to the instance's console output (`server/console.rs`), so it must not be sent on
  every step, least of all while a button is held.
- `Counter`'s input has no Enter handler: keep the tab's `keydown` on an element around it, and
  check that Enter on a − or + button still only steps.
- `max`: the component needs one. Nova sets no limit on `length`, so `u32::MAX`.
- An emptied field becomes 1 when it loses focus (`Counter`), where today it means `[console]
  log_length`. Accept that, or keep the default in the caller.
- `style/main.css`: the counter's input is styled under `.field` only; make the same rules apply
  in `.log-bar`, and check that the bar stays on one line, or wraps cleanly on a 390px phone.
- Browser: both languages, light and dark, mouse, keyboard and a held button.

**Open question.** "Log lines" is read here as the *Log Length* field, not as the log's text.

## 171. *Launch Instance*: see each security group's rules in the *Security Groups* step

> ✅ **Done.** `Choice::details` holds one line per rule (`security_group_choices`, remote groups
> by name), and both pickers (`PickList` and `PickTable`, `components/pick.rs`) add an expand
> button to security group rows; the rules don't pick the row, and filtering keeps them open.
> So the wizard, the port dialogs, *Edit Security Groups* and *Edit Port Security Groups* have
> it (the last two draw `PickTable`, not the wizard's list). Lines, not a table; they read as on
> the instance page, untranslated. Test `security_group_choices_keep_each_groups_rules`. Checked
> on the test cloud: the wizard (mouse, keyboard, filter) and *Edit Security Groups* in Spanish,
> nothing submitted. Not seen in a browser: a group with no rules.

**Goal.** The *Security Groups* step of *Launch Instance* lists each group by name and
description, so choosing one means knowing its rules beforehand or leaving the wizard. Let each
row expand to show its rules, as Horizon's step does: direction, ether type, protocol, port
range and remote (an address range, or another group by name).

**Implementation.** The rules already come with the group list (`security_groups_raw`,
`server/fetch.rs`), so no new request; no write.

- `server/mapping/choices.rs::security_group_choices`: keep each group's rules on the choice.
  `Choice` (`model/choice.rs`) has no field for them: add one (e.g. `details: Vec<String>`,
  `#[serde(default)]`), rather than reusing `refs`, which holds IDs. `describe_rule_with`
  (`server/mapping/network.rs`) already writes a one-line rule with remote groups by name, as
  the instance's *Overview* shows them through `group_rules`; reuse it.
- `components/pick.rs::PickList`: a row with details gets an expand button beside its name, and
  the rules in a row below it. The button must not pick the row (a click anywhere on the row
  does today) and needs `aria-expanded`, keyboard use and a translated label. A group with no
  rules says so. Expanding one row leaves the others, the filter and the picks as they are.
- `ChoiceSet::SecurityGroups` and `SecurityGroupIds` also feed *Edit Security Groups* and *Edit
  Port Security Groups*, which draw the same list, so they gain the expander too. Check the
  other users of `SecurityGroupIds` (`components/ops/security_groups.rs`, the port dialogs).
- Tests: the mapper keeps the rules, naming a remote group; a group without rules; the other
  choice sets have none.
- `FEATURES.md`: *Security Groups step* becomes ✅.

**Open question.** One line per rule, as on the instance page, or Horizon's small table with a
column per attribute. Start with the lines unless the user prefers the table.

## 172. Refresh button: a short animation on click

> ✅ **Done.** One turn of the arrow (.5s), none under reduced motion. The click's time is kept in
> `TableState` (`Spin`, `components/table.rs`) so a rebuilt button finishes the turn. Leptos reuses
> the button's element on a refetch, so each rebuild takes the other of two identical animations,
> which restarts it at the time already gone (a negative delay alone made the arrow jump ahead).
> A second click during a turn lets it run on. `js-sys` added for the clock. Checked in the browser
> on *Key Pairs* and an alarm's *History* table (progress continuous, over at about 500 ms) and
> with reduced motion (no animation); the empty *History* note's button was not seen live.

**Goal.** Clicking a table's refresh button gives no sign that anything happened: when the list
comes back unchanged, the page looks the same, so people click again. Turn the button's arrow
once on click, so the click is seen to have been taken. Moonlight's own feature (*Refresh button
per table* under *Beyond Horizon* in `FEATURES.md`).

**Implementation.** Front end only; no new request, no write, no new text.

- `RefreshButton` (`components/table.rs`) is the only refresh button: every `DataTable` with
  `on_refresh` draws it, and so does the empty *History* tab of an alarm (`pages/alarms.rs`).
  Change it there; spin its `svg` with a keyframe in `style/main.css`.
- The catch: a refetch rebuilds the table (the `Transition` closures call `render(data.get(), …)`),
  so the button clicked is replaced by a new one when the answer arrives, and a fast answer would
  cut a plain CSS animation short. Keep the click's time outside the table, as `TableStates` does
  for filter and sort, and let the new button finish the turn (e.g. a negative `animation-delay`
  for the time already gone). The alarm tab has its own rebuild to cover.
- The pages that refresh on a timer (`*ing` volumes, stacks in progress) must not spin it: only
  a click does.
- Motion follows the tokens on `:root`: short, no bounce, and nothing under
  `prefers-reduced-motion`.
- Check in the browser: a fast list and a slow one, a second click during the turn, the alarm
  *History* tab, and reduced motion.

**Open question.** One turn (start with this), or spinning until the new data arrives, which also
shows how long the read takes but needs a loading signal passed to the button from every page.

## 173. *Create Load Balancer*: a diagram of what is being built

> ✅ **Done.** Chosen by the user on the mockup: the diagram over the step, folded by default behind
> *Diagram*, a box click goes to its step, no heading, and every field and control of the wizard
> left as it was. `components/lb_diagram.rs` (pure `diagram()` and `LbDiagram`), drawn between the
> stepper and the step pane when `Dialog::lb_diagram` is set (not a `Step::figure`, which scrolls
> with the fields). Flavor, zone, connection limit, advanced options, persistence and TLS to
> members show in their boxes. Unfolded, the fields give way; below 760px or 640px of height the
> strip shrinks and scrolls too. Checked in the browser (nothing submitted) in both languages,
> light and dark, at 1502, 800 and 390px wide.
>
> **Look** (2026-12-14, option A of `new-branding/mockup/lb-diagram-look.html`, chosen by the
> user): each box is a card with a Mística icon on a tinted tile (globe, intranet, network port,
> managed LAN, computer, shield; *intranet* is the *Load Balancers* section card's too). Colour
> means state: accent for the traffic path, `--ok` for the monitor, `--danger-ink` for a value
> still to choose, grey dashes for a part empty or not created. The arrows' dashes move, except
> with reduced motion. Box lines wrap to two before the ellipsis; between 761 and 960px the tiles
> are hidden. Browser-checked (nothing submitted): 1502px dark, 390px, then 900px and 1280px light
> in Spanish, with a pool switched off.

**Goal.** The wizard's five steps (*Load Balancer*, *Listener*, *Pool*, *Members*, *Health
Monitor*) ask for objects whose relation is not obvious to someone who has not built one. A
diagram in the wizard shows how traffic goes from the VIP through the listener and the pool to the
members, with the monitor checking them, and fills in with what has been chosen. Horizon has no
such diagram: it goes under *Beyond Horizon* in `FEATURES.md` when it ships.

**Implementation.** Front end only; steps, rules and the request sent do not change.

- First a clickable mockup, `new-branding/mockup/lb-diagram.html` (git-ignored), to decide the
  placement and what each box says. Build only once the user has approved it.
- The wizard is `create_load_balancer_dialog` (`components/ops/octavia.rs`). A step's diagram is
  `Step::figure` and the `Figure` enum (`components/dialog.rs`), used so far by *Create Firewall
  Group* (`components/flow.rs`).
- `FirewallFlow` is static. This one reads the form's values (`values`, `choices`), so the figure
  needs them passed in where the wizard pane renders it. A side panel also needs its own place in
  the wizard's layout (`style/main.css`), and a place on narrow screens.
- Parts switched off (*Create …*) show as not created, as the steps they close do.
- Every label in `src/i18n.rs`, in both languages; an `aria-label` or a text reading of the
  diagram; light and dark; a 390px phone with no sideways overflow.
- The `when` rules that hide the diagram's parts get tests; the built action's tests must not
  change.

**Open questions.** Placement (over the step's fields, or beside them), and whether clicking a box
goes to its step.

## 174. Admin: unhealthy-service counters on the Hypervisors and System Information tabs

> ✅ **Done** (2026-12-18). Counters on the tabs only, as decided: `Tabs` (`pages/details.rs`) takes
> optional `counts`, drawn as a red `.tab-count` pill with an `aria-label`. Pure rules in
> `model/admin.rs`: `HostService::unhealthy` (enabled and down, never reported, or Nova's
> `forced_down`, a new field read by `mapping::host_services`), `NetworkAgent::unhealthy`
> (`admin_up && !alive`), `HypervisorRow::unhealthy` (enabled and down); a disabled one is never
> counted. `SystemInfo::unhealthy` and `Hypervisors::unhealthy` feed the five tabs from data the
> pages already hold, so no API call is added. Tests for each rule. Browser: the test cloud had
> every host up, so no counter showed; the pill itself was seen on *Stuck Resources*. Not built:
> the server-side cache of `os-services` (nothing needs it without sidebar counters).

**Goal.** An admin should see that something is down without opening four tabs. A small counter
(a red pill with a number, hidden at zero) sits beside the label of each tab that lists services:

- *Hypervisors* › *Hypervisor* and *Compute Host*.
- *System Information* › *Compute Services*, *Block Storage Services* and *Network Agents*.

Tabs only (the user's decision, 2026-12-18): no sidebar, group or dashboard-switcher counters,
because those would need Moonlight to call the APIs from every admin page. The counters use data
the two pages already load, so they add no API call. Horizon has nothing like it (its tables only
colour the *State* column), so it goes under *Beyond Horizon* in `FEATURES.md` when it ships.

**Definition of unhealthy**: a service that is **enabled and down**.

- Nova and Cinder services (`HostService`): `enabled && !up`. A service that never reported
  (`updated_at` is `None`) counts too. Nova's `forced_down` counts as down (decided: yes), when
  the SDK returns it; add the field to `HostService` and the mapper.
- Hypervisors (decided: yes): `status` enabled and `state` down, from `os-hypervisors`.
- Neutron agents (`NetworkAgent`): `admin_up && !alive`.
- A **disabled** service or hypervisor that is down is *not* counted: it is how an operator takes
  a host out for maintenance, so counting it would leave the badge on permanently. It stays grey
  in the *State* column as today.

**Implementation.**

- One pure function per kind in `model/admin.rs`, next to the rows: `HostService::unhealthy()`,
  `NetworkAgent::unhealthy()`, `HypervisorRow::unhealthy()`. Unit tests for enabled/down,
  disabled/down, up, never reported, `forced_down`.
- `Tabs` (`pages/details.rs`) takes `Vec<K>` labels today; give it an optional count per tab
  (`Vec<(K, u32)>`) and render the pill beside the label. `SystemInfoPage` and `HypervisorsPage`
  (`pages/admin.rs`) compute the counts from the `SystemInfo` / hypervisors data they already
  hold, so a refresh updates them with the table.
- Server cache (decided: yes): both pages read Nova's `os-services`, so a short cache (a few
  seconds, per session) lets *Hypervisors* and *System Information* share that call instead of
  repeating it when the admin moves between them. Look at the existing session cache in
  `server/` first; if it has no fit, record that and skip, since the counters need no call of
  their own.
- Style in `style/main.css`: a danger pill that reads in light and dark and is not colour alone
  (the number, and an `aria-label` such as *3 services down*). Every label in `src/i18n.rs`, both
  languages. No new action, so no dry-run test.

**Out of scope** (decided): instances in `ERROR` or stuck tasks as another kind of unhealthy, and
any counter outside the tabs.

## 175. Admin: global search by ID, IP, MAC or name, jumping to the resource

> ✅ **Done** (2026-12-18). First slice: instances, volumes, snapshots, images, networks, ports,
> routers and floating IPs. `model::classify_search` (UUID with or without dashes, IP, MAC, name),
> `fetch::admin_search` (a UUID by ID per service, a 404 being no hit; an IP through ports,
> floating IPs and servers; a MAC through ports; a name through the paged lists' first filter;
> 25 rows per kind, each kind failing on its own), `mapping::search_hit`, `api::admin_search`
> (admin only, GETs only), `/admin/search?q=` (`AdminSearchPage`, one hit opens at once) and a
> Mística *SearchField* in the top bar (`AdminSearchBox`, `components/layout.rs`: icon, floating
> label, clear button; always in the markup so hydration matches, shown to admins on `/admin`
> pages, hidden below 720px). Browser: a name matched two instances; an IP matched two ports of
> two projects. Not done: Heat stacks, key pairs and security groups, the `/` shortcut, and a
> popover instead of a page.

**Goal.** "Whose is this IP?", "which instance has this MAC?", "what is this UUID?" are the questions
an admin gets all day, and Horizon answers each by opening a list, choosing a project and
filtering. A search box in the Admin top bar takes a UUID, an IPv4/IPv6 address, a MAC or a name
fragment and lists what matches across every project (instances, ports, floating IPs, volumes,
snapshots, images, networks, routers, load balancers), each hit with its type, project and a link
to its detail page. One exact hit goes straight to it.

**Implementation.**

- Recognise the input first (UUID, IP, MAC, other) so each kind runs only the calls that can match:
  an IP → ports `fixed_ips` filter (all projects), floating IPs `floating_ip_address`, instances
  `ip`; a MAC → ports `mac_address`; a UUID → one `GET` per kind, 404s ignored, in parallel;
  a name → the servers' and networks' `name` filter, capped (25 per kind) with a *more…* link to
  the filtered Admin list (the filters of item 88, `FilterBar`).
- One server function `api::admin_search(q)` (`require_admin` first), each kind failing on its own
  (`model::Fallible`) and skipped when the catalog lacks the service. The cost chip shows the calls.
- Project and owner names through the existing name lookups (item 64 filters Neutron by project).
- Front end: a box in the Admin layout (`components/layout.rs`) opening a results popover or
  `/admin/search?q=`; a result is a `link`. Shortcut `/` to focus it. i18n both languages.
- Tests: the input classifier (UUID with and without dashes, IPv6, MAC forms), the mapping of each
  kind's hit, the cap. No write, so no dry-run test.

**Open questions.** Popover or page; whether to search Heat stacks, keypairs and security groups
(by name) in the first slice.

## 176. Admin › Unused resources: find what nobody uses, and delete it in bulk

> 🚧 **In progress** (2026-12-18). `/admin/unused` (*System › Unused Resources*, icon
> `ARCHIVE`, needs the network service): `fetch::admin_unused` reads whole lists (marker paging,
> 1000 rows a request, at most 10 requests a list, else that tab says it is too long to judge)
> and the pure rules in `mapping/admin.rs` pick the candidates: volumes `available` with no
> attachment, floating IPs with no port, ports `DOWN` with no device and no owner, snapshots
> whose volume is in no project, security groups on no port and named by no other group's rule
> (never `default`), networks with no port (never shared or external); one test per rule. The
> page keeps rows idle (`updated_at`, not `created_at`: a volume detached long ago is the point)
> for 7 / 30 / 90 days (default 30, `stuck_for` reused), one tab per kind with counter pills, the
> row checkboxes and the panel's own bulk delete (`OsAction::VolumeDelete`, `FloatingIpRelease`,
> `PortDelete`, `SnapshotDelete`, `SecurityGroupDelete`, `NetworkDelete`: no new request shape),
> never preselected, with a hint that "unused" is a suggestion. Browser (test cloud, dry-run, no
> dialog submitted): 8 API calls, 1.28 s; 48 volumes, 21 floating IPs, 14 ports, 15 security
> groups, no snapshots or networks; 90 days leaves 16 volumes. Not done: the *Images* tab (needs
> every instance's image, the heavy one), the age as a per-kind default, an open question still:
> floating IPs kept for DNS are listed.

**Goal.** Clouds accumulate leftovers that cost quota and storage: volumes attached to nothing for
weeks, unassociated floating IPs, ports `DOWN` with no device, snapshots whose volume is gone,
images no instance uses, security groups attached to no port, networks with no ports. Horizon
makes the admin find each by eye. A page *Admin › System › Unused Resources* has one tab per
kind, listing every project's candidates with the project, the age (`created_at`), and the
existing row checkboxes and *Delete* bulk button (item 10), run in the background (item 87).

**Implementation.**

- Read-only first, writes reuse the existing delete actions (`OsAction`s of each panel; no new
  request shape, so the existing dry-run tests still apply and one test per tab's selection rule).
- Rules as pure functions over rows already mapped: volume `available` with no attachments and
  older than N days; floating IP with no `port_id`; port `DOWN` with empty `device_id` and no
  `device_owner`; snapshot whose `volume_id` is not in the volume list; security group not
  referenced by any port or instance and not `default`; image owned by a project and used by no
  instance (needs the instance list: heavy, last slice). Age threshold chosen in the page header
  (7 / 30 / 90 days), default 30.
- Use the paged Admin fetches of item 88; a tab loads only when opened. Say plainly that "unused"
  is a suggestion: a volume can be a deliberate spare, so deletion is never preselected.
- Gate like the Admin panels (`needs::ADMIN`); hide a tab when its service is missing.

**Open questions.** The default age; whether to count a floating IP kept for DNS as unused.

## 177. Admin › Stuck resources: instances, volumes and snapshots in a transient state for too long

> ✅ **Done** (2026-12-18). `/admin/stuck` (*System › Stuck Resources*, card icon `IconErrorLight`):
> `fetch::admin_stuck` reads each transient or failed status (`STUCK_*_STATUSES` in
> `model/admin.rs`) with the paged lists' server-side filter, [`FAN_OUT`] at a time, 22 GETs plus
> the project names. `Owned` gained `updated` (Nova `updated`, Cinder `updated_at`). The page
> keeps rows older than 15 min / 1 h / 6 h / 24 h (`stuck_for`, client side, so changing it costs no
> call), oldest first, in the Admin instance, volume and snapshot columns plus *Stuck for*, with
> their usual menus (*Reset State*, *Force Delete*) and the counter pills of item 174. Browser
> (test cloud, 1 h): 25 instances, 5 volumes, 19 snapshots, 23 API calls, 1.2 s. Not done: the
> Overview card with the three counts, a `task_state` filter for statuses Nova lists as `ACTIVE`.

**Goal.** An instance in `BUILD`, `ERROR` or a task state for an hour, a volume `creating` /
`deleting` / `error_*` for a day, a snapshot `creating`: these are what an admin hunts for each
morning, with filters one at a time. One page lists them all, oldest first, with the time stuck,
the project and the rescue actions item 156 added (*Reset State*, *Force Delete*) in each row's
menu.

**Implementation.**

- A page under Admin (a tab set on *System › Unused Resources*' sibling, or in *Overview*: decide
  with 176). Data from the paged Admin lists with the server-side status filter (item 88): servers
  with `status` in (`BUILD`, `ERROR`) or a `task_state`; volumes and snapshots in the transient or
  `error*` statuses. "For too long" compares `updated_at` with now against a threshold chosen in
  the header (15 min / 1 h / 1 day).
- Pure `stuck_for(updated_at, now)` and the status sets, unit tested. The rows are the existing
  Admin rows (`Owned<…>`) with their menus, so no new action.
- The *Overview* could show the three counts as a card linking here (leave for later; it adds
  calls to a page that has few).

**Open questions.** Thresholds per kind (an instance `BUILD` of an hour is stuck, a `resize` may not
be).

## 178. Admin › Hypervisors: *Drain Host*, one action to disable a host and move its instances off

> ✅ **Done** (2026-12-18). *Drain Host* in the Compute Host row menu of an enabled `nova-compute`
> (needs compute 2.53, `needs::SERVICE_TOGGLE`): `migrate_host_item(lang, host, Some(service_id))`
> in `ops/admin_compute.rs` is *Migrate Host*'s dialog plus a required *Reason*; its batch starts
> with `ComputeServiceSet { enabled: false, reason }`, then one live or cold migration per ticked
> instance (stopped ones cold), so no new action and the `OsAction::Batch` dry-run preview shows
> the ordered requests (test
> `draining_a_host_disables_its_service_before_moving_the_instances`). The Compute Host tab has an
> *Instances* column from the hypervisors' `running_vms` (a link to the host's instances, a green
> *Drained* pill at zero). Browser (test cloud, dry-run): the dialog lists the host's 42 instances
> ticked and the submit button waits for the confirmation; nothing was submitted. Not done: waiting
> for each live migration (the batch sends them one after another and a refusal does not stop the
> rest, as in *Migrate Host*), skipping instances Nova would refuse.

**Goal.** Maintenance on a compute host today means: disable the service with a reason, then
migrate each instance, one dialog at a time (or *Migrate Host* once item 153 is verified). *Drain
Host* does it as one confirmed action: disable `nova-compute` with a reason (offering the
ticket text the admin types), then live-migrate or cold-migrate every instance, in the background
with the progress card of item 87, and show what is left on the host. Horizon has no equivalent.

**Implementation.**

- Compose existing actions as a batch: `ComputeServiceSet { enabled: false, reason }` first, then the
  per-instance migrate actions of item 153 (`ChoiceSet::HostInstances`, scheduler picks the
  target). A dry-run test asserts the exact ordered requests.
- Dialog: reason (required, as *Disable Service*), live vs. cold, instance list ticked (excluding
  instances that cannot move: with a local config drive or pinned, show why when Nova refuses).
- A *Drained* check afterwards: the host's instance count (`host` filter with `all_tenants`) as a
  pill in the *Compute Host* row, so the admin sees `0 instances` before powering it off.
- Gated by the compute extensions item 153 uses (`needs::EVACUATE`'s neighbours); `admin_only`.

**Open questions.** Whether to wait for each live migration (Nova allows several at once; the
default `max_concurrent_live_migrations` is 1 on the source).

## 179. Admin › Hypervisors: instances of a host one click away, and host names as links

> ✅ **Done** (2026-12-18). `components::pager::instances_on_host` builds
> `/admin/instances?f=host&q=…` (the Admin instance list already had the `host` filter). Linked: the
> *Hostname* and *Instances* cells of the *Hypervisor* tab and the *Host* of `nova-compute` rows in
> the *Compute Host* and *Compute Services* tabs (Cinder's `host@backend` is not a Nova host). Browser:
> a host's link listed 42 instances, its count. Not done: the reverse link from an instance's host.

**Goal.** The *Compute Host*, *Hypervisor* and *Compute Services* rows show the host name as plain
text and the *Hypervisor* row's *Instances* count as a number. An admin wants to click it and
see those instances. Make the host name a link to Admin › Instances filtered by that host
(Nova's `host` filter, which the instance list's `FilterBar` may not offer yet), and the count too.
The same on an instance's *Host* in Admin › Instances, going the other way.

**Implementation.**

- Add a `host` filter to the Admin instances `FilterDef` table (`model/mod.rs`, item 88) and a
  `with_filter` link from `host_service_columns` and `hypervisor_columns` (`pages/admin.rs`).
- Test: the filter's param name reaches Nova's query; the link href is encoded.
- No new fetch.

## 180. Admin › Quotas overview: projects near or over their quota

**Goal.** To know who is running out of quota an admin opens each project. A table of every project
with vCPUs, RAM, instances, volumes, GB and floating IPs as *used / limit* bars, sorted by the
fullest, with a pill for ≥ 80% and for over quota, and *Edit Quotas* (item 82, already there) in
the row's menu. Horizon shows only one project's quotas at a time.

**Implementation.**

- Nova `limits` and Cinder/Neutron quota usage need the project's scope: for other projects use
  `os-quota-sets/{id}?detail=true` (Nova, Cinder) and `quotas/{id}/details` (Neutron), one set of
  calls per project, so page it (item 88) and fetch only the visible page. Measure on the test
  cloud before choosing the page size.
- Reuse `mapping::quota_rows` and the `Quota` bars of the Project › Quotas page (item 82).
- Pure `usage_ratio` and the threshold pills with tests.

**Open questions.** Cost on a cloud with hundreds of projects: show only projects with usage, or
only on demand per filter.

## 181. Admin › Capacity: how many more instances of each flavor fit

> ✅ **Done** (2026-12-18). *Capacity* tab of Hypervisors (with Placement): `fetch::admin_capacity`
> lists the flavors and asks `allocation_candidates?resources=VCPU:n,MEMORY_MB:m&limit=1000`
> once per distinct vCPU/RAM pair (disk is never asked or counted: only compute limits the number,
> 2026-12-18 on the user's request), [`FAN_OUT`] at a
> time, at placement 1.16 (`limit` is 1.16: at 1.14 Placement refuses it with a 400). Instead of
> counting hosts, `mapping::capacity_fits` sums for each host in the allocation requests the least
> over the classes of `(capacity - used) / amount` from `provider_summaries`, so it is the number
> of instances that fit, and the hosts that take at least one. A `~` marks flavors with extra specs
> Placement's query does not weigh (`specs_not_counted`: `resources:`, `trait:`, `hw:`, PCI,
> aggregate matching): an upper bound, as the tab's hint says. Test
> `capacity_sums_what_each_host_still_holds`. Browser (test cloud): 210 flavors, 49 API calls,
> 0.85 s, none refused. Not done: the count per aggregate; a config item listing the resources the
> count weighs (`cpu`, `memory`, and possibly `disk`), now fixed to CPU and memory (the user asked
> for it later, not now).

**Goal.** The *Hypervisor Summary* donuts say how much CPU, RAM and disk are used, not whether the
next 8 vCPU / 32 GB instance will fit, which depends on fragmentation across hosts. A *Capacity*
tab on Hypervisors lists the flavors with *how many more fit now* (and per aggregate), from
Placement's allocation candidates, so an admin can answer a project's request without trying it.

**Implementation.**

- Needs Placement (the *Resource Provider* tab already checks it). Per flavor: `GET
  /allocation_candidates?resources=VCPU:n,MEMORY_MB:m,DISK_GB:d&limit=1000`, counting providers
  that can host at least one; run them in parallel with a cap, flavors paged. Take the flavor's
  `resources:`/`trait:` extra specs into account or say they are ignored.
- Read-only; no new action. The count is an upper bound for one instance on one host: label it.
- A pure `flavor_resources(flavor)` and the count mapper tested on fixtures.

**Open questions.** Whether the extra specs (traits, NUMA) can be reproduced faithfully; if
not, scope to flavors without them.

## 183. Dialogs: fields that appear or disappear fade, so what is below slides

> ✅ **Done** (2026-12-29, 1.0.45). `components/reveal.rs`: `reveal()` for `FieldView` and a
> `Reveal` block for the `help_for` notes, the PromQL wizard's instance list and the empty notes
> of the metadata and time window editors. CSS transitions (`[data-reveal]`,
> `--motion-reveal` 220ms, `0ms` under reduced motion) rather than the Web Animations API.
> Only changes after the user's first click or key in the dialog (`Touched`) and within the
> step on screen are animated. `ease_height` stands aside while something is opening or closing.
> Grid rows can't go below zero, so the pane has no `row-gap`: the space between rows is each
> child's `margin-bottom`, which closes with the field. Browser (*Edit Volume*, *Create
> Network*): a field eases 22px to 0 and back with the footer following, two quick toggles end
> right, nothing animates on open or on *Next*, row spacing is unchanged, and with
> `--motion-reveal: 0ms` it is instant. A field beside one that stays only fades; if it was the
> taller of the two, the row still shortens at once. Not checked: Firefox, Safari, a phone
> width, *Launch Instance*.

**Goal.** In every wizard, a control that depends on another one (*Volume size* under *Create new
volume*, a monitor's HTTP fields, a subnet's DHCP pools) pops in or out, and everything below
jumps. It should fade and open or close instead, as the rules step did in the mockup of the
autoscaling wizard (item 182), which the user approved as smooth on 2026-12-23. That means 220 ms,
opacity plus height, padding and margin, and nothing under `prefers-reduced-motion`.

**Implementation.** One place covers the wizards, and the one-step dialogs with them: `FieldView`
(`components/dialog.rs`) hides a field with `style:display` from its `shown` closure.

- A client-only helper beside `components/resize.rs` that runs the Web Animations API on the
  field's element: open from nothing to its measured size, or close and only then set
  `display: none`. A closed field takes a negative top margin equal to the grid's row gap, so no
  gap is left behind to jump.
- Animate only when `visible` or `hide_empty` changes within the step on screen, never on a step
  change (`in_step`), on opening the dialog or when its choice lists first load.
- A value is submitted by the `visible` rules, not by the element, so a field that is still
  closing is already left out. Check that a field toggled twice quickly ends in the right state.
- `ease_height` (item 117) already eases the dialog's own height: check the two do not fight.
- Short fields share a grid row: there only opacity should change, unless the whole row goes.
- The same helper for optional blocks outside `FieldView`: field notes shown by `help_for`,
  `promql_wizard.rs`, and the editors' empty notes.

This goes further than item 98's limit (only `opacity`, `transform` and colours): the height moves
too, because a fade alone still jumps. It is one short animation on the user's own click, never on
table rows.

## 185. Volumes: an *Enable Secure Boot* switch

> 🚧 **In progress.** Built on 2026-12-29 (branch `secure-boot-185`, 1.0.45), not yet tried
> on a cloud or in the browser. *Edit Volume* has the switch (`components/ops/volumes.rs`),
> `OsAction::VolumeUpdate.secure_boot` sends `os-set_image_metadata` or
> `os-unset_image_metadata` (`server/actions/block_storage.rs`), and the mapper reads
> `Volume.secure_boot` / `needs_q35`: `q35` is sent only for an x86_64 (or unstated) disk whose
> machine type isn't already a q35 one. 799 tests pass, both clippy variants are clean.
> The switch is red (the user's choice over a warning). Tried on the test cloud on 2026-12-29:
> the properties reached Nova (Q35, UEFI firmware), but a Windows image installed for BIOS found
> no boot loader. Switching it off leaves `uefi` and `q35` set, so Moonlight can't undo that.
> **Left:** a launch with a UEFI-installed image, checking Secure Boot in the guest.

**Goal.** An *Enable Secure Boot* switch next to *Bootable*, which sets on the volume the
properties Nova needs to boot it with UEFI and Secure Boot (not instance metadata, the user's
requirement). *Launch as Instance* from that volume then needs nothing more. Horizon has no such
switch. The user moved it here from the launch wizard on 2026-12-29.

**Decided** by the user on 2026-12-29: this is the way to go. The properties are set on the
volume, from *Edit Volume*, and the volume is then launched; no switch in *Launch Instance*.

**What Nova needs** (Nova's `admin/secure-boot` and `admin/uefi` pages, read on 2026-12-29):

- `hw_firmware_type=uefi` and `os_secure_boot=required`, and on x86_64 `hw_machine_type=q35`.
- libvirt with KVM or QEMU, on a host with the `COMPUTE_SECURITY_UEFI_SECURE_BOOT` trait.
- A flavor with `os:secure_boot=disabled` conflicts with the property: Nova refuses it.
- The guest must be installed for UEFI and signed. A BIOS-only system will not boot.

Nova reads them from the volume's `volume_image_metadata` when the boot source is a *volume*
(`nova/block_device.py`, `get_bdm_image_metadata`). With source *image*, even with *Create new
volume*, it reads the Glance image instead, so the launch wizard is left as it is.

**Checked in upstream code** (2026-12-29), not tried on a cloud: Nova keeps those keys from
`volume_image_metadata` (`nova/block_device.py`), and `os_secure_boot=required` makes the
scheduler ask for the trait (`nova/scheduler/utils.py`). The libvirt driver's choice of firmware
for a volume-backed instance was not read. Before building, try it once by hand: set the
properties with `openstack volume set --image-property`, boot the volume and run
`mokutil --sb-state` in the guest.

The manual test, on a spare bootable volume made from a UEFI image (not run yet):

```bash
openstack volume set --image-property hw_firmware_type=uefi \
  --image-property os_secure_boot=required --image-property hw_machine_type=q35 <volume>
```

Launch an instance from it: `mokutil --sb-state` in the guest should say `SecureBoot enabled`.
*No valid host* may mean no host has the trait, which only an admin can check.

**Implementation.** *Edit Volume* only (where *Bootable* is today), no waiting:

- `components/ops/volumes.rs` (`volume_items`): the switch, shown while *Bootable* is on, and
  starting on when the volume's image metadata (`server/mapping/volume.rs`) already says
  `os_secure_boot=required`. Offered for `available` volumes: a running instance does not change.
  Its tip says the system on the disk must support UEFI. i18n in both languages.
- `OsAction::VolumeUpdate` gets `secure_boot: Option<bool>`, sent only when the switch changed,
  like `bootable`. On: `os-set_image_metadata`. Off: `os-unset_image_metadata` for
  `os_secure_boot` only, since the disk may still need UEFI. SDK modules under
  `block_storage::v3::volume`; this is not the volume's plain `metadata`.
- Dry-run tests assert the exact requests, and that an unchanged switch sends nothing new.
- Cinder's default policy lets any project member set and unset image metadata
  (`cinder/policies/volume_metadata.py`); show Cinder's error if a cloud forbids it.

**Out of scope** (the user, 2026-12-29, "for now"): *Bootable* and *Secure Boot* on *Create
Volume*. If asked again: `POST /volumes` takes no `bootable`, which follows from the source, and
Cinder copies image metadata while it builds from an image, snapshot or volume, so *Secure Boot*
would have to wait for `available`.

**Open questions.**

- Machine type: `q35` is x86_64 only. Leave it out when `hw_architecture` says otherwise.
- Whether the test cloud has a host with the trait; without one a launch ends in *No valid
  host*.

## Also pending (from the PoC)

- `deny.toml` silences one advisory: RUSTSEC-2024-0436, `paste` is unmaintained, a build-time
  proc-macro reached through Leptos's `either_of`; drop the entry when Leptos drops it. CI's
  `cargo deny` doesn't check `loadtest/`, where `goose` still brings `chrono`
  (`cargo deny --manifest-path loadtest/Cargo.toml check advisories`).
- Validate `MOONLIGHT_WRITES=on` end to end on DevStack or a lab project.
- OIDC login (Keystone WebSSO, Horizon's `WEBSSO_*` settings): item 80. Token renewal: item 77, discarded.
- The login page's `<Title text=…>` closure (`pages/login.rs`) sometimes panics during SSR
  with `the sandboxed-arenas feature is active, but no Arena is active` (reactive_graph 0.2.16,
  backtrace through `I18n::t`): it runs after its owner is gone. Seen twice per dev run while
  testing item 80; sign-in unaffected. Likely the same disposed-signal pattern as AGENTS.md §6
  (`try_get`).
- Identity on clouds that enforce Keystone system scope (`[oslo_policy] enforce_scope = true`):
  user and role admin calls need a system-scoped token, so a second, system-scoped connection in
  `os.rs` (from item 57; ttcp-dev doesn't enforce it).
- Admin dashboard: item 85.
- `scripts/dev.sh status` said `stopped` while the `cargo leptos watch` started by `restart` was
  still compiling (2026-10-31, after `target/` was deleted); `stop` killed it. The status check
  should find the watch process during the first build too.
- Disk: `target/` reached 35 GB on 2026-10-31 (19 GB free); per AGENTS.md, delete the
  `incremental` directories first when space runs low.
- Paging for large projects (from item 27): item 88 does it for the Admin lists; Project panels
  can reuse it once a project nears ~1000 rows (in October 2026 the largest had 31, 0.3 s).
- `[server] base_path` (Horizon's `WEBROOT`): serve Moonlight under a sub-path such as
  `/dashboard` (routes, `/pkg` assets, server function URLs, cookie path).
- Several Keystones selectable at login (Horizon's `AVAILABLE_REGIONS`): login form, session and
  the connection cache keyed by Keystone URL.
- Instance resize, rebuild, migrate. (Console and log: item 31; image upload: item 45.)
- Container image and OpenShift deployment; optional shared cache.
