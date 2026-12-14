# Moonlight configuration

Moonlight reads TOML files named `moonlight.conf`.
[`moonlight.conf.example`](moonlight.conf.example) lists every key with its default and the
Horizon setting it replaces. Only `[keystone] url` is required: a missing key, or a missing
section, always gets the default shown below.

## Where settings come from

Files are layered the way oslo.config layers Nova's and Neutron's; later values win, key by key.
Lowest to highest:

1. Built-in defaults.
2. The files: each `--config-file PATH` in command-line order, or else the first that exists
   of `~/.moonlight/moonlight.conf`, `~/moonlight.conf`, `/etc/moonlight/moonlight.conf`,
   `/etc/moonlight.conf`.
3. Every `*.conf` in each `--config-dir DIR`, or else in the first `moonlight.conf.d/` found
   in the same places, sorted by name (`10-base.conf` before `20-site.conf`).
4. The environment variables of the first table (containers, secrets). Empty ones count as
   unset.

The start-up log lists the files read, in order; the cookie key is never logged. Unknown keys
and invalid values stop the server and name the file that caused them.

For development, keep a git-ignored `moonlight.conf` in the repository and start the server
with it:

```bash
cp moonlight.conf.example moonlight.conf
cargo leptos watch -- --config-file moonlight.conf
```

## Core settings

These can also be set with an environment variable, which overrides every file.

| Key | Variable | Default | Meaning |
|---|---|---|---|
| `[server] tls_cert_file` | `MOONLIGHT_TLS_CERT_FILE` | unset (plain HTTP) | PEM certificate chain, leaf first. With `tls_key_file`, Moonlight serves HTTPS itself (see [HTTPS](#https) below). |
| `[server] tls_key_file` | `MOONLIGHT_TLS_KEY_FILE` | unset (plain HTTP) | PEM private key of that leaf: PKCS#8, PKCS#1 or SEC1. Set both keys or neither: only one of them stops start-up. |
| `[keystone] url` | `MOONLIGHT_KEYSTONE_URL` | — (required) | Keystone public endpoint, **without** `/v3` (the SDK runs version discovery). |
| `[keystone] default_domain` | `MOONLIGHT_DEFAULT_DOMAIN` | `Default` | Pre-filled domain on the login form. |
| `[keystone] default_region` | `MOONLIGHT_DEFAULT_REGION` | first region in the catalog | Region selected after login. |
| `[keystone] multidomain` | `MOONLIGHT_MULTIDOMAIN` | `false` | Several Keystone domains in use (Horizon's `OPENSTACK_KEYSTONE_MULTIDOMAIN_SUPPORT`): admins get Identity › Domains and *Set Domain Context*, which scopes the Projects, Users and Groups lists to that domain. |
| `[session] cookie_key` | `MOONLIGHT_COOKIE_KEY` | random per start-up | Base64, ≥ 64 bytes. Encrypts the session cookie. If unset, sessions end on every restart. |
| `[session] secure_cookies` | `MOONLIGHT_SECURE_COOKIES` | `true` | `Secure` session cookie named `__Host-ml_session`, plus HSTS. Set `false` only for plain-HTTP development. |
| `[session] public_url` | `MOONLIGHT_PUBLIC_URL` | unset (the request's `Host`) | The URL users open (`https://cloud.example.com`). Writes (every request but `GET`, `HEAD` and `OPTIONS`) must come from this origin: browsers that send `Sec-Fetch-Site` are checked with it, others by comparing `Origin` with this URL, or with `Host` when unset. Set it when a reverse proxy rewrites `Host`. |
| `[writes] mode` | `MOONLIGHT_WRITES` | `dry-run` | `off`, `dry-run` or `on` (see the README, *Writes*). |
| `[ui] help_url` | `MOONLIGHT_HELP_URL` | unset (hidden) | *Help* link in the user menu (http(s) only). |
| `[ui] change_password_url` | `MOONLIGHT_CHANGE_PASSWORD_URL` | unset (hidden) | *Change Password* link in the user menu. |
| `[plugins] enabled` | `MOONLIGHT_PLUGINS` (comma-separated) | none | Opt-in panels: `load-balancer` (Octavia), `orchestration` (Heat), `qos` (Network QoS, and the QoS policy of router gateways and floating IPs) `trunk` (Trunks), `key-manager` (Barbican's Secrets, Containers and Orders) `alarming` (Aodh: Monitoring › Alarms), `firewall` (FWaaS v2: Network › Firewall, where Neutron has the `fwaas_v2` extension), `dns` (Designate: *DNS Domain* and *DNS Name* of floating IPs, where Neutron also has `dns-integration`) and `backup` (Cinder: Volumes › Backups, and *Create Volume Backup* in a volume's menu; enable it only where `cinder-backup` runs, since the catalog can't tell). Each shows only where the cloud offers it (the service in the catalog, or the Neutron extension); its server functions refuse calls otherwise. |
| `[plugins] admin_managed` | `MOONLIGHT_PLUGINS_ADMIN_MANAGED` (comma-separated) | none | Enabled plugins that only the `admin` role manages: `qos` and `trunk` (any other name, or one not in `enabled`, stops start-up). Other users get no *Network QoS* or *Trunks* panel and no create, edit or delete, but still pick the QoS policies of their project and the shared ones for router gateways and floating IPs. This only changes what Moonlight offers: anyone with a token can call Neutron, so to restrict them for real set Neutron's `policy.yaml` too (check its defaults on your release, trunks in particular). To hide a QoS policy from users, don't share it. |
| `[log] filter` | `RUST_LOG` | `moonlight=info,warn` | Log filter (`tracing` syntax). |
| `[log] file` | `MOONLIGHT_LOG_FILE` | unset (stdout only) | Write the log to this file instead of stdout, e.g. `/var/log/moonlight/moonlight.log`. The directory must exist and be writable, or Moonlight does not start. Files are created `0640` at most: they name users and client addresses (never tokens). Rotation and format: `[log] rotation`, `keep`, `stdout`, `format` below. |
| `[log] trusted_proxies` | `MOONLIGHT_TRUSTED_PROXIES` | `1` | Proxies in front of Moonlight that append to `[log] client_ip_header`. The client is the entry this many places from the right (the leftmost when the list is shorter): entries further left were sent by the client and can be forged. `2` for a CDN plus a balancer; `0` takes the leftmost entry, which a client can set to dodge the sign-in throttle. |

### HTTPS

By default Moonlight speaks plain HTTP and expects a proxy in front to terminate TLS. With
`[server] tls_cert_file` and `tls_key_file` set it serves HTTPS on the same address
(`LEPTOS_SITE_ADDR`, `0.0.0.0:3000` in the container), HTTP/1.1 and HTTP/2, TLS 1.2 and 1.3
(rustls), and nothing on plain HTTP. Use it when the last hop must be encrypted too, e.g. an
OpenShift `reencrypt` Route with a certificate from the service CA.

```toml
[server]
tls_cert_file = "/etc/moonlight/tls/tls.crt"
tls_key_file = "/etc/moonlight/tls/tls.key"
```

Both files are read at start-up; a missing, unreadable or mismatched pair stops Moonlight with
`configuration error: …` naming the file. They are checked again every minute, and a changed
pair is loaded without a restart once it is valid (logged at `info`): new connections get the
new certificate, open ones keep theirs. A pair caught half-written or that doesn't match is
logged at `warn` and the previous certificate stays. On Kubernetes, mount the Secret as a
directory, never with `subPath`, or renewals never reach the pod. Keep
`[session] secure_cookies = true`. Client certificates and OCSP stapling are not supported.

### Post-quantum TLS

Moonlight's TLS (rustls with aws-lc-rs, not the system's OpenSSL) supports post-quantum key
exchange and certificates in both directions. There is nothing to switch on.

- **Key exchange:** the hybrid `X25519MLKEM768` is preferred when Moonlight connects to the
  cloud. As a server, Moonlight follows the client's order, so a client that lists `X25519` first
  gets `X25519`. The hybrid can't be made mandatory.
- **Certificates:** ML-DSA-44, -65 and -87 work for `[server] tls_cert_file` and for the CAs in
  `[tls] ca_file`. They need TLS 1.3 and peers that support ML-DSA.
- **One certificate:** Moonlight serves a single pair, so with an ML-DSA one, clients without
  ML-DSA can't connect at all. An ECDSA or RSA certificate still gets the hybrid key exchange
  with clients that offer it first; use ML-DSA only where you control every client, or let a
  proxy in front choose the certificate.
- **Behind a proxy:** the proxy decides what browsers get. Moonlight's settings cover only the
  proxy's connection to it.

A private CA and a certificate with OpenSSL 3.5 or later (`-noenc` leaves the keys unencrypted:
keep `ca.key` off the server and `tls.key` readable only by the service):

```bash
openssl req -x509 -newkey ML-DSA-65 -noenc -days 365 -keyout ca.key -out ca.pem \
  -subj "/CN=My PQ CA" \
  -addext "basicConstraints=critical,CA:TRUE" \
  -addext "keyUsage=critical,keyCertSign,cRLSign"
openssl req -x509 -CA ca.pem -CAkey ca.key -newkey ML-DSA-65 -noenc -days 90 \
  -keyout tls.key -out tls.crt -subj "/CN=moonlight.example.com" \
  -addext "subjectAltName=DNS:moonlight.example.com" \
  -addext "basicConstraints=critical,CA:FALSE" \
  -addext "keyUsage=critical,digitalSignature" \
  -addext "extendedKeyUsage=serverAuth"
```

Point `[server] tls_cert_file` and `tls_key_file` at `tls.crt` and `tls.key`, and import
`ca.pem` as a trusted root in each client. For a cloud whose endpoints use such a CA, set
`[tls] ca_file` to it and restart Moonlight. To see what a connection negotiates:

```bash
openssl s_client -connect moonlight.example.com:3000 -servername moonlight.example.com \
  -CAfile ca.pem -verify_return_error </dev/null 2>&1 |
  grep -E 'Peer signature type|Negotiated TLS1.3 group|Peer Temp Key'
```

`Peer signature type: mldsa65` and `Negotiated TLS1.3 group: X25519MLKEM768` mean both are
post-quantum; `Peer Temp Key: X25519` means a classical key exchange. No `Peer signature type` line
means the handshake failed.

## Settings after Horizon's `local_settings.py`

File only, no environment variable. The last column names the Horizon equivalent.

### Connection and session

| Key | Default | Meaning | Horizon |
|---|---|---|---|
| `[keystone] interface` | `public` | Catalog interface for every service: `public`, `internal` or `admin`. | `OPENSTACK_ENDPOINT_TYPE` |
| `[tls] ca_file` | unset (system store) | PEM bundle for a cloud signed by a private CA. A file without a usable certificate makes every connection fail (with `verify = false` it is only logged). | `OPENSTACK_SSL_CACERT` |
| `[tls] verify` | `true` | `false` disables certificate checks: test clouds only. | `OPENSTACK_SSL_NO_VERIFY` |
| `[session] revoke_on_logout` | `true` | Keystone revokes the token on logout (`DELETE /v3/auth/tokens`, sent only with `[writes] mode = "on"`). The server forgets the token in every mode. | `TOKEN_DELETION_DISABLED` (inverted) |
| `[session] timeout_minutes` | `60` | A sign-in lasts at most this long, even if the token lives longer. | `SESSION_TIMEOUT` |
| `[session] token_margin_seconds` | `60` | A token this close to expiring counts as expired. | `TOKEN_TIMEOUT_MARGIN` |
| `[session] password_expiry_warning_days` | unset (off) | Banner this many days before the password expires. | `PASSWORD_EXPIRES_WARNING_THRESHOLD_DAYS` |
| `[cache] lookup_seconds` | `30` | How long the flavors, images, networks and volumes a page fetches only to show names are reused, per token, project and region. A write through Moonlight clears them at once on the replica that served it; changes made elsewhere, or through another replica without session affinity, show within this time. `0` = off. | — |

### Login page

| Key | Default | Meaning | Horizon |
|---|---|---|---|
| `[login] domain_choices` | `[]` (free text) | Domains offered as a dropdown; the server refuses any other. | `OPENSTACK_KEYSTONE_DOMAIN_CHOICES` |
| `[login] domain_hidden` | `false` | No domain field: everyone signs in to `[keystone] default_domain`. Not with `domain_choices`. | `OPENSTACK_KEYSTONE_MULTIDOMAIN_SUPPORT` |
| `[login] password_autocomplete` | `false` | Let the browser remember the password. | `HORIZON_CONFIG["password_autocomplete"]` |
| `[login] password_reveal` | `true` | Show the button that reveals the password. | `HORIZON_CONFIG["disable_password_reveal"]` |
| `[login] max_failures` | `5` | Failed sign-ins per username (and per address, with `[log] client_ip_header`) before Moonlight stops asking Keystone. `0` = off. Counted per process. | — (Keystone's `lockout_failure_attempts`) |
| `[login] lockout_seconds` | `300` | How long that lasts, from the last failure. | — |
| `[login] message_file` | unset | Text file shown above the form, e.g. a maintenance notice. | `MESSAGES_PATH` |

### WebSSO (federated sign-in)

Sign-in through the identity provider Keystone federates with (OIDC, SAML), as Horizon's
WebSSO (roadmap 80). Moonlight has no Identity › Federation panels: identity providers,
mappings and protocols are managed in Keystone directly. Users who signed in this way get a
`v3websso` `clouds.yaml` on API Access (`[api_access] websso_clouds_yaml_template`); its
`openrc` still needs a Keystone password, which the page tells them, pointing to application
credentials.

With `enabled`, a federated choice sends the browser to
`{keystone_url}/v3/auth/OS-FEDERATION/websso/{id}?origin=…` (or, with `idp_mapping`,
`…/identity_providers/{idp}/protocols/{protocol}/websso?origin=…`). `origin` is
`[session] public_url`'s origin followed by `/auth/websso` (e.g.
`https://cloud.example.com/auth/websso`), so `public_url` is required, and Keystone's
`[federation] trusted_dashboard` must list that exact URL.

Keystone sends the token back with a cross-site POST, which Moonlight accepts on that one path
only from a browser that started the sign-in there: the login form posts the choice to
`/auth/websso/start` (same-origin only, so no other site can start a sign-in), whose redirect
sets a one-use, encrypted `__Host-ml_sso` cookie (`SameSite=None; Secure`, 10 minutes). Signing
in at the identity provider must therefore finish within 10 minutes, in the same browser.
Browsers accept that `Secure` cookie on `http://localhost` and `http://127.0.0.1`, so plain-HTTP
development works.

The callback also checks the POST's `Origin`. By default it accepts Keystone's origin, `null`
(sent by a Keystone page with `Referrer-Policy: no-referrer`) or none; any page can send `null`,
so with `strict_origin` it accepts Keystone's origin only. Each WebSSO sign-in is logged with the
`origin` it came with: turn `strict_origin` on once those lines show your Keystone's origin.
Even then, an attacker can race a user who is at the identity provider at that moment, posting
their own token before Keystone's arrives; Keystone's POST carries nothing more to check.

| Key | Default | Meaning | Horizon |
|---|---|---|---|
| `[websso] enabled` | `false` | An *Authenticate using* select on the login page. | `WEBSSO_ENABLED` |
| `[websso] choices` | `[]` | Its options, in order: `{ id, label }`. `credentials` is the password form; any other ID (letters, digits, `.`, `_`, `-`) is a Keystone federation protocol or a key of `idp_mapping`. At least one besides `credentials`. An empty `label` shows the ID, or *Keystone Credentials* (translated) for `credentials`. | `WEBSSO_CHOICES` |
| `[websso] initial_choice` | the first choice | Preselected choice. | `WEBSSO_INITIAL_CHOICE` |
| `[websso] idp_mapping` | `{}` | Choice ID → `{ idp, protocol }`, for Keystone's per-provider WebSSO URL. | `WEBSSO_IDP_MAPPING` |
| `[websso] keystone_url` | `[keystone] url` | Keystone as the browser reaches it (with or without `/v3`). | `WEBSSO_KEYSTONE_URL` |
| `[websso] strict_origin` | `false` | The token callback accepts only Keystone's own `Origin`, refusing `null` and a missing header. | — |
| `[websso] logout_url` | unset (`/login`) | Where logout sends a user who signed in through WebSSO, after Moonlight's own logout. Moonlight can't delete the identity provider's cookies (another site), so without it the next WebSSO sign-in goes through without a password. With OIDC through Keystone's `mod_auth_openidc`, use its redirect URI with `?logout=<URL-encoded return URL>`: it ends its own session and the provider's (its `end_session_endpoint`, e.g. ADFS's `/adfs/oauth2/logout`). | `WEBSSO_DEFAULT_REDIRECT_LOGOUT` |

### Interface

| Key | Default | Meaning | Horizon |
|---|---|---|---|
| `[ui] bug_url` | unset (hidden) | *Report a Bug* link in the user menu. | `HORIZON_CONFIG["bug_url"]` |
| `[ui] default_theme` | `system` | `system`, `light` or `dark`, until the user picks one. | `DEFAULT_THEME` |
| `[ui] default_language` | the browser's | `en` or `es`, until the user picks one. | — |
| `[ui] poll_interval_ms` | `5000` | Refresh of resources in transition (building, resizing…), at least 1000. | `HORIZON_CONFIG["ajax_poll_interval"]` |
| `[ui] show_error_details` | `false` | Send OpenStack's full error text, which names internal endpoints, to the browser. Off: kind, service and request ID only; the log keeps the full text. | — |
| `[ui] show_cli` | `false` | Show, in a collapsed *CLI equivalent* item of the result dialog, the `openstack` commands that do what an instance, network or router creation, a load balancer change or an alarm action (`python-aodhclient`) did (a chain passes new IDs through shell variables; the admin password and the customization script are not printed). Independent of `show_requests`. | — |
| `[ui] show_requests` | `false` | Show the REST requests an action sent (method, path, body; secrets masked) in its result dialog, the instance *Log*/*Console* tabs and *Preview Stack*, and in dry-run the requests it would send. Off: they never reach the browser; results show only *Done* or the errors. | — |
| `[ui] background_batch_from` | `10` | A bulk action with this many items or more runs in the background: the dialog closes and a card at the bottom right counts the items done (sent 5 at a time), lists failures and ends with a summary. Closing the tab stops it; the items not yet sent are not sent. `0` = every batch in its dialog. | — (Moonlight's own) |
| `[ui] page_size` | `100` | Rows per page of the paged lists (roadmap 88): the Admin lists load one page and filter and sort on the server, whatever the cloud's size. 1–999: a page asks for one row more than this, and the APIs cap a request at 1000. `0` = no paging, every row at once with a search box on the page. | `API_RESULT_PAGE_SIZE` (Horizon: 20) |
| `[ui] paged_lists` | `admin` | Which lists `page_size` applies to: `admin` (the big Admin lists) or `all` (the Project panels too). | — (Moonlight's own) |
| `[ui] quota_edit` | `all` | Who sees *Edit Quotas* on Project › Quotas (roadmap 112): `all` (everyone; each service's policy decides), `admin` (tokens with the `admin` role) or `off` (nobody, the page is read-only). The server refuses a quota update of the session's project the same way, so a hidden button can't be bypassed. Another project's quotas (Identity › Projects › *Quotas*) always need the `admin` role; Admin › *Defaults* is not affected. | — (Horizon never edits quotas from the project dashboard) |
| `[ui] max_list_items` | `10000` | Most rows a full (unpaged) list may have (roadmap 104). Full lists load 1000 rows per request; past this many the page shows *List too large* instead of a cut list. Use the paged lists (`page_size`, `paged_lists`) for bigger clouds. `0` = no cap. | — (Moonlight's own) |
| `[ui] deleted_instances_days` | `7` | Compute › Instances' *Show deleted* (roadmap 124) for users without the `admin` role: Nova shows them deleted servers only through `changes-since`, so the toggle lists the instances that changed in this many past days, deleted ones included. Admins always see every deleted instance Nova still keeps (until `nova-manage db archive_deleted_rows`). `0` hides the toggle from non-admins. | — (Moonlight's own) |

### Launch Instance

Horizon's `LAUNCH_INSTANCE_DEFAULTS`, `OPENSTACK_HYPERVISOR_FEATURES` and
`CREATE_INSTANCE_FLAVOR_SORT`.

| Key | Default | Meaning |
|---|---|---|
| `[launch] create_volume` | `true` | Image sources boot from a new volume. |
| `[launch] hide_create_volume` | `false` | Hide *Create New Volume* from the wizard, so `create_volume` decides for every image or instance snapshot launch: `true` always boots from a new volume (*Volume Size* and *Delete Volume on Instance Delete* stay), `false` always uses the hypervisor's local disk (a start-up warning says so). The wizard only; the server does not refuse a request that differs. Horizon: `LAUNCH_INSTANCE_DEFAULTS['hide_create_volume']`. |
| `[launch] config_drive` | `false` | *Configuration Drive* preselected. |
| `[launch] disable_image` | `false` | Hide images as a boot source. |
| `[launch] disable_instance_snapshot` | `false` | Hide instance snapshots as a boot source. |
| `[launch] disable_volume` | `false` | Hide volumes as a boot source. |
| `[launch] disable_volume_snapshot` | `false` | Hide volume snapshots as a boot source. At least one source must stay. |
| `[launch] requires_keypair` | `false` | A key pair must be chosen. |
| `[launch] can_set_password` | `false` | Offer an admin password field (masked in request previews). |
| `[launch] flavor_sort` | `ram` | Flavor order: `id`, `name`, `ram`, `disk` or `vcpus`. |
| `[launch] flavor_sort_reverse` | `false` | Reverse that order. |
| `[launch] flavor_families` | `[]` | *Family* chips over the wizard's flavor list, in this order: `{ name = "C", match = ["C?.*", "CP*"] }`. A flavor belongs to the first family with a pattern that matches its name (`*` any run, `?` one character; case counts); one that matches none shows under *All* only, and a family without flavors has no chip. Every entry needs a name, unique, and a pattern. Files only: no environment variable. |

### Network

Horizon's `OPENSTACK_NEUTRON_NETWORK` and `ALLOWED_PRIVATE_SUBNET_CIDR`.

| Key | Default | Meaning |
|---|---|---|
| `[network] default_dns_nameservers` | `[]` | Prefilled DNS servers when creating a subnet. |
| `[network] enable_ipv6` | `true` | Offer IPv6 when creating subnets. |
| `[network] fip_topology_check` | `true` | *Associate Floating IP* only offers ports that a router with an external gateway reaches. |
| `[network] topology_max_networks` | `50` | *Network Topology* draws its *Topology* and *Graph* tabs only up to this many networks (own, shared and external); above it they show a note instead, and the *List* view stays available. `0` = no limit. |
| `[network] supported_provider_types` | `["*"]` (every type) | Admin › *Create Network*'s provider types, in this order: `local`, `flat`, `vlan`, `gre`, `vxlan`, `geneve`. Checked by the server too. |
| `[network.segmentation_id_range] <type>` | the type's full range | `[min, max]` segmentation IDs admins may pick for that type, e.g. `vlan = [1000, 1999]`; must lie within the type's own range. |
| `[network.allowed_private_subnet_cidr] ipv4` | `[]` (anything) | IPv4 ranges new subnets must fall in; checked by the server too. |
| `[network.allowed_private_subnet_cidr] ipv6` | `[]` (anything) | The same for IPv6. |

### Admin dashboard

| Key | Default | Meaning | Horizon |
|---|---|---|---|
| `[admin] flavor_edit` | `false` | Admin › Flavors' *Edit Flavor*. Nova can't change a flavor: saving deletes it and creates it again with the same ID, then puts its extra specs and project access back (the values are checked first, so a refused one leaves the flavor alone). Running instances keep their size. | `ENABLE_FLAVOR_EDIT` |
| `[admin] filter_first` | `[]` | Paged Admin lists that show nothing, without asking the cloud, until a filter is given: any of `instances`, `volumes`, `snapshots`, `floating_ips`, `networks`, `routers`, `trunks`, `images`, `volume_groups`, `group_snapshots`. Applies while `[ui] page_size` pages the list (with `0` the whole list loads and is searched in the browser). | `FILTER_DATA_FIRST` |

### Images, console, API access and logs

| Key | Default | Meaning | Horizon |
|---|---|---|---|
| `[images] disk_formats` | `raw`, `qcow2`, `vdi`, `vhd`, `vmdk`, `iso`, `aki`, `ami`, `ari`, `docker`, `ploop` | Formats offered; *Upload to Image* keeps those Cinder supports. | `OPENSTACK_IMAGE_BACKEND["image_formats"]` |
| `[images] default_visibility` | `private` | Preselected visibility of new images: `private`, `shared`, `community`, `public`. | `CREATE_IMAGE_DEFAULTS["image_visibility"]` |
| `[images] allow_location` | `false` | Offers *URL* as an *Image Source* in *Create Image* (the button is always there): Glance downloads the image from an `http(s)` address (`web-download` import; the cloud must enable it). | `IMAGES_ALLOW_LOCATION` |
| `[images] upload` | `off` | Offers *File* as an *Image Source* in *Create Image*. `proxy`: the browser sends the file to Moonlight, which streams it to Glance without keeping any of it. `direct`: the browser sends it straight to Glance's endpoint with a scoped token for that request; Glance needs CORS for Moonlight's origin (`[cors] allowed_origin`, with `PUT` and `X-Auth-Token` allowed), and the page receives that token (never stored or logged; it is what the user's own session could do). Both are sent only with `[writes] mode = on`. | `HORIZON_IMAGES_UPLOAD_MODE` (`off`, `legacy`, `direct`) |
| `[images] max_upload_gb` | `20` | Largest file *File* accepts, in GiB; checked before the upload starts and again by the server. | — |
| `[images] reserved_properties` | `[]` | Image property keys that *Update Metadata* hides and that Moonlight refuses to write (on the server too), besides Glance's own `os_glance_*`, which are always reserved. The catalog picker leaves them out. | `IMAGE_RESERVED_CUSTOM_PROPERTIES` |
| `[images] pills` | `[]` | Custom property keys shown as small pills under each image's name, in this order, in the Images list and in *Launch Instance* › *Source*. The pill shows the property's value and, on hover, its name; an image without the property gets no pill. Glance's own fields (`disk_format`…) are not metadata and never show. The *Source* filter also matches the values. | — |
| `[console] enabled` | `false` | Instance *Log* and *Console* tabs, and their *View Log* and *Console* entries in the instance menus. Both tabs are Nova POSTs, sent only when this is on **and** `[writes] mode = on`; dry-run shows the request. | — |
| `[console] type` | `auto` | Remote console: `auto` (VNC, then SPICE), `vnc` or `spice`. | `CONSOLE_TYPE` |
| `[console] log_length` | `35` | Lines the *Log* tab shows first. | `INSTANCE_LOG_LENGTH` |
| `[key_manager] allow_payload` | `false` | *Show Payload* on a secret's page (`key-manager` plugin): the secret material reaches the browser, fetched on click only, never cached, and wiped from Moonlight's memory when dropped. | — |
| `[alarming] types` | all | The alarm types *Create Alarm* offers (`alarming` plugin), Aodh's names: `prometheus`, `event`, `gnocchi_resources_threshold`, `gnocchi_aggregation_by_metrics_threshold`, `gnocchi_aggregation_by_resources_threshold`. Prometheus and Aodh's event listener don't show in the catalog, so list only what your Aodh evaluates; the Gnocchi types also need Gnocchi (`metric`) in the catalog. An unknown name stops start-up; the server refuses to create a type not listed. Existing alarms of any type are still shown and edited. Env: `MOONLIGHT_ALARM_TYPES` (comma-separated). | — |
| `[alarming] recreate_on_edit` | `false` | *Edit Alarm* and *Enable Alarm* create a new alarm with the changes and then delete the old one, instead of changing it in place (`PUT`). Turn it on for an Aodh without the fix for Launchpad bug #2173654, which stores an alarm changed in place without `evaluate_timestamp`, so the evaluator never selects it again. The new alarm gets a new ID (Aodh always picks it), its history starts empty, and the first step of *Edit Alarm* says so. The create runs first: if Aodh refuses it, the old alarm stays. *Disable Alarm* stays a `PUT`. Turn it off once Aodh has the fix. Env: `MOONLIGHT_ALARM_RECREATE_ON_EDIT`. | — |
| `[api_access] clouds_yaml_name` | `openstack` | Entry name in the downloaded `clouds.yaml`. | `OPENSTACK_CLOUDS_YAML_NAME` |
| `[api_access] clouds_yaml_profile` | unset | os-client-config vendor profile in `clouds.yaml`. | `OPENSTACK_CLOUDS_YAML_PROFILE` |
| `[api_access] openrc_template` | built-in | Path to a Jinja template for API Access's `openrc` (see below). | `OPENRC_CUSTOM_TEMPLATE` |
| `[api_access] clouds_yaml_template` | built-in | Path to a Jinja template for API Access's `clouds.yaml`. | `OPENSTACK_CLOUDS_YAML_CUSTOM_TEMPLATE` |
| `[api_access] app_credential_openrc_template` | built-in | Path to a Jinja template for a new application credential's `openrc`. | (fixed in Horizon) |
| `[api_access] app_credential_clouds_yaml_template` | built-in | Path to a Jinja template for a new application credential's `clouds.yaml`. | (fixed in Horizon) |
| `[api_access] websso_clouds_yaml_template` | built-in | Path to a Jinja template for API Access's `clouds.yaml` when the user signed in through WebSSO. The built-in one uses `auth_type: v3websso` (the `keystoneauth-websso` plugin signs in through the browser) with the sign-in's `identity_provider` (empty without `[websso] idp_mapping`) and `protocol`, which are also template variables. | — |
| `[log] client_ip_header` | unset | Header with the client's address behind a proxy, e.g. `X-Forwarded-For` or `X-Real-IP`; logged with sign-ins and writes, and counted by `[login] max_failures`. Which entry is used: `[log] trusted_proxies`. | `SECURE_PROXY_ADDR_HEADER` |
| `[log] rotation` | `daily` | With `[log] file`: `daily` or `hourly` start a new file named after the date (`moonlight.log.2026-10-29`, `…-13` hourly, UTC); `never` writes `moonlight.log` itself, for the system's `logrotate` (with `copytruncate`: Moonlight does not reopen the file on `SIGHUP`). | `LOGGING` handlers |
| `[log] keep` | `true` | On restart, append to the current log file (`true`, `yes`, `enabled`, `on`) or start it empty (`false`, `no`, `disabled`, `off`). A number is the old meaning of `keep` (files kept): it is read as `max_files`, with a warning at start-up. | — |
| `[log] max_files` | `7` | Log files kept, the current one included; older ones are deleted at start-up and then every hour, never the current one. `0` = all. With `never`, there is one file, so this only matters if old dated files are in the directory. | `backupCount` |
| `[log] stdout` | `false` | Also write to stdout when `[log] file` is set (e.g. while developing). | — |
| `[log] format` | `text` | `text`, or `json` (one object per line) for log shippers; applies to every output. | `LOGGING` formatters |

**Download templates.** The `openrc` and `clouds.yaml` files are rendered on the server from
Jinja templates ([minijinja](https://docs.rs/minijinja)); the built-in ones are in
`src/server/templates/`. A template from Horizon works unchanged: its variables have the same
names (`auth_url`, `tenant_id`, `tenant_name`, `project_id`, `project_name`, `user.username`,
`user.id`, `user_domain_name`, `project_domain_id`, `region`, `regions`, `interface`,
`cloud_name`, `profile`, `os_identity_api_version`, `os_auth_version`, and for application
credentials `application_credential_id`, `application_credential_name`,
`application_credential_secret`, and for WebSSO sessions `identity_provider` and `protocol`),
Horizon's `shellfilter` filter exists and `{% load … %}` lines
are ignored. Moonlight's own templates quote with the `sh` (single-quoted shell word) and `yaml`
(double-quoted scalar) filters. Blocks trim their own line (`trim_blocks`, `lstrip_blocks`). Each
template is compiled and rendered once with sample values at start-up: an unreadable file or a
syntax error stops Moonlight with the file and the error.

Every response also carries `X-Frame-Options: DENY` and `frame-ancestors 'none'` (Horizon's
`DISALLOW_IFRAME_EMBED`, always on).

## Leptos

Leptos itself is configured in `[package.metadata.leptos]` in `Cargo.toml` (address, ports,
output names) and can be overridden with `LEPTOS_*` variables.
