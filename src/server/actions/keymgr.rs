//! Barbican writes: secrets, containers, ACLs; orders; project quotas.
//!
//! The requests are the SDK's. Their builders derive `Debug` with the payload or the
//! passphrase in them, so a built request is never formatted or logged.

use super::*;
use openstack_sdk::api::key_manager::v1 as km;
use zeroize::Zeroizing;

/// Barbican's secret types (`POST /v1/secrets` `secret_type`).
pub const SECRET_TYPES: [&str; 6] = ["symmetric", "public", "private", "passphrase", "certificate", "opaque"];

/// The user IDs of an ACL: they go in the body, but are checked like IDs: one per
/// entry, no separators.
fn acl_users(users: &[String]) -> R<Vec<Cow<'_, str>>> {
    for u in users {
        check_id(u)?;
        if u.contains(',') || u.contains(char::is_whitespace) {
            return Err(AppError::invalid(format!("not a valid user ID: {u:?}")));
        }
    }
    Ok(users.iter().map(|u| Cow::from(u.as_str())).collect())
}

/// The payload as it is sent: `None` when there is none. `application/octet-stream`
/// payloads are base64, checked here so a typo fails before sending, without the
/// whitespace a pasted block carries. Wiped when dropped.
fn secret_payload(s: &SecretSpec) -> R<Option<Zeroizing<String>>> {
    use base64::Engine;
    let Some(p) = s.payload.as_ref().filter(|p| !p.0.is_empty()) else {
        return Ok(None);
    };
    match s.payload_content_type.as_str() {
        "text/plain" => Ok(Some(Zeroizing::new(p.0.clone()))),
        "application/octet-stream" => {
            let clean = Zeroizing::new(p.0.split_whitespace().collect::<String>());
            let decoded = base64::engine::general_purpose::STANDARD
                .decode(clean.as_bytes())
                .map(Zeroizing::new);
            decoded.map_err(|_| AppError::invalid("the payload is not valid base64"))?;
            Ok(Some(clean))
        }
        other => Err(AppError::invalid(format!("unsupported payload content type {other}"))),
    }
}

/// `POST /v1/secrets`, borrowing `payload` (from [`secret_payload`]). Barbican
/// refuses a content type without a payload, so both go together.
fn secret_request<'a>(s: &'a SecretSpec, payload: Option<&'a str>) -> R<km::secret::create::Request<'a>> {
    if !SECRET_TYPES.contains(&s.secret_type.as_str()) {
        return Err(AppError::invalid(format!("unknown secret type {}", s.secret_type)));
    }
    let mut b = km::secret::create::Request::builder();
    b.secret_type(enum_of::<km::secret::create::SecretType>(
        &s.secret_type,
        "secret type",
    )?);
    if let Some(n) = opt(&s.name) {
        b.name(Some(Cow::from(n)));
    }
    if let Some(p) = payload {
        b.payload(p);
        b.payload_content_type(Some(Cow::from(s.payload_content_type.as_str())));
        if s.payload_content_type == "application/octet-stream" {
            b.payload_content_encoding(km::secret::create::PayloadContentEncoding::Base64);
        }
    }
    if let Some(a) = opt(&s.algorithm) {
        b.algorithm(a);
    }
    if let Some(n) = s.bit_length {
        let n = i32::try_from(n).ok().filter(|n| *n > 0);
        b.bit_length(n.ok_or_else(|| AppError::invalid("the bit length must be positive"))?);
    }
    if let Some(m) = opt(&s.mode) {
        b.mode(m);
    }
    if let Some(e) = opt(&s.expiration) {
        b.expiration(e);
    }
    b.build().map_err(build_err)
}

/// The roles each container type takes (`None`: any, for `generic`), and the
/// ones it requires. Barbican's `certificate` is what Octavia's
/// `TERMINATED_HTTPS` listeners read.
pub fn container_roles(container_type: &str) -> Option<(&'static [&'static str], &'static [&'static str])> {
    match container_type {
        "certificate" => Some((
            &["certificate", "private_key", "private_key_passphrase", "intermediates"],
            &["certificate"],
        )),
        "rsa" => Some((
            &["public_key", "private_key", "private_key_passphrase"],
            &["public_key", "private_key"],
        )),
        _ => None,
    }
}

/// `POST /v1/containers`: secrets by role, as refs. Each ref must be an
/// http(s) URL ending in a safe ID; roles of a typed container are
/// checked and each used once.
fn container_request<'a>(
    name: Option<&'a str>,
    container_type: &str,
    secrets: &'a [(String, String)],
) -> R<km::container::create::Request<'a>> {
    if !["generic", "certificate", "rsa"].contains(&container_type) {
        return Err(AppError::invalid(format!("unknown container type {container_type}")));
    }
    let mut refs = Vec::new();
    for (role, r) in secrets {
        let role = non_empty(role, "role")?;
        // `…/secrets/{id}` and nothing after the ID.
        let id = r
            .trim_end_matches('/')
            .rsplit_once("/secrets/")
            .map(|(_, id)| id)
            .filter(|id| !id.contains('/'));
        match id {
            Some(id) if r.starts_with("https://") || r.starts_with("http://") => check_id(id)?,
            _ => return Err(AppError::invalid(format!("not a secret reference: {r}"))),
        }
        let secret = km::container::create::SecretRefsBuilder::default()
            .name(Some(Cow::from(role)))
            .secret_ref(r.as_str())
            .build()
            .map_err(build_err)?;
        refs.push(secret);
    }
    if let Some((allowed, required)) = container_roles(container_type) {
        let roles: Vec<&str> = secrets.iter().map(|(r, _)| r.trim()).collect();
        if let Some(r) = roles.iter().find(|r| !allowed.contains(r)) {
            return Err(AppError::invalid(format!(
                "a {container_type} container has no {r} role"
            )));
        }
        if let Some(r) = required.iter().find(|r| !roles.contains(r)) {
            return Err(AppError::invalid(format!("a {container_type} container needs a {r}")));
        }
        if (1..roles.len()).any(|i| roles[..i].contains(&roles[i])) {
            return Err(AppError::invalid("each role takes one secret"));
        }
    }
    let mut b = km::container::create::Request::builder();
    b._type(enum_of::<km::container::create::Type>(
        container_type,
        "container type",
    )?);
    b.secret_refs(refs);
    if let Some(n) = name.map(str::trim).filter(|n| !n.is_empty()) {
        b.name(n);
    }
    b.build().map_err(build_err)
}

/// `POST /v1/orders`: `{"type", "meta": {…}}`. The spec is checked
/// again here ([`OrderSpec::check`]), whatever the dialog allowed; the
/// passphrase is masked in previews (`SECRET_KEYS`).
fn order_request(o: &OrderSpec) -> R<km::order::create::Request<'_>> {
    o.check().map_err(AppError::invalid)?;
    let mut meta: Vec<(&str, Value)> = Vec::new();
    if let Some(n) = opt(&o.name) {
        meta.push(("name", json!(n)));
    }
    meta.push(("algorithm", json!(o.algorithm())));
    meta.push(("bit_length", json!(o.bit_length)));
    if let Some(m) = opt(&o.mode) {
        meta.push(("mode", json!(m)));
    }
    meta.push(("payload_content_type", json!("application/octet-stream")));
    if let Some(e) = opt(&o.expiration) {
        meta.push(("expiration", json!(e)));
    }
    if let Some(p) = o.passphrase.as_ref().filter(|p| !p.0.is_empty()) {
        meta.push(("passphrase", json!(p.0)));
    }
    km::order::create::Request::builder()
        ._type(o.order_type.as_str())
        .meta(meta.into_iter())
        .build()
        .map_err(build_err)
}

/// `OrderCreate`: `POST /v1/orders`; Barbican generates the key (or key pair) and answers
/// with an `order_ref`.
pub(super) async fn order_create(x: &mut Exec<'_>, spec: &OrderSpec) -> R<()> {
    x.create(order_request(spec)?, "order").await?;
    Ok(())
}

/// `OrderDelete`: `DELETE /v1/orders/{id}` (the generated secrets stay).
pub(super) async fn order_delete(x: &mut Exec<'_>, id: &str) -> R<()> {
    let ep = km::order::delete::Request::builder()
        .id(non_empty(id, "order")?)
        .build()
        .map_err(build_err)?;
    x.send(ep).await
}

/// `SecretCreate`: `POST /v1/secrets` (the payload is masked in the preview).
pub(super) async fn secret_create(x: &mut Exec<'_>, spec: &SecretSpec) -> R<()> {
    let payload = secret_payload(spec)?;
    x.create(secret_request(spec, payload.as_ref().map(|p| p.as_str()))?, "secret")
        .await?;
    Ok(())
}

/// `SecretDelete`: `DELETE /v1/secrets/{id}`.
pub(super) async fn secret_delete(x: &mut Exec<'_>, id: &str) -> R<()> {
    let ep = km::secret::delete::Request::builder()
        .id(non_empty(id, "secret")?)
        .build()
        .map_err(build_err)?;
    x.send(ep).await
}

/// `ContainerCreate`: `POST /v1/containers`.
pub(super) async fn container_create(
    x: &mut Exec<'_>,
    name: &Option<String>,
    container_type: &str,
    secrets: &[(String, String)],
) -> R<()> {
    x.create(
        container_request(name.as_deref(), container_type, secrets)?,
        "container",
    )
    .await?;
    Ok(())
}

/// `ContainerDelete`: `DELETE /v1/containers/{id}` (its secrets stay).
pub(super) async fn container_delete(x: &mut Exec<'_>, id: &str) -> R<()> {
    let ep = km::container::delete::Request::builder()
        .id(non_empty(id, "container")?)
        .build()
        .map_err(build_err)?;
    x.send(ep).await
}

/// `SecretAclSet`: `PUT /v1/secrets/{id}/acl`, replacing the `read` ACL. That is the
/// SDK's `acl::acl`; its `acl::set` is a `PATCH`.
pub(super) async fn secret_acl_set(x: &mut Exec<'_>, id: &str, project_access: &bool, users: &[String]) -> R<()> {
    let read = km::secret::acl::acl::ReadBuilder::default()
        .project_access(*project_access)
        .users(acl_users(users)?)
        .build()
        .map_err(build_err)?;
    let ep = km::secret::acl::acl::Request::builder()
        .secret_id(non_empty(id, "secret")?)
        .read(read)
        .build()
        .map_err(build_err)?;
    x.send(ep).await
}

/// `SecretAclDelete`: `DELETE /v1/secrets/{id}/acl`, back to the default (project access).
pub(super) async fn secret_acl_delete(x: &mut Exec<'_>, id: &str) -> R<()> {
    let ep = km::secret::acl::delete::Request::builder()
        .secret_id(non_empty(id, "secret")?)
        .build()
        .map_err(build_err)?;
    x.send(ep).await
}

/// `ContainerAclSet`: `PUT /v1/containers/{id}/acl`, replacing the `read` ACL.
pub(super) async fn container_acl_set(x: &mut Exec<'_>, id: &str, project_access: &bool, users: &[String]) -> R<()> {
    let read = km::container::acl::acl::ReadBuilder::default()
        .project_access(*project_access)
        .users(acl_users(users)?)
        .build()
        .map_err(build_err)?;
    let ep = km::container::acl::acl::Request::builder()
        .container_id(non_empty(id, "container")?)
        .read(read)
        .build()
        .map_err(build_err)?;
    x.send(ep).await
}

/// `ContainerAclDelete`: `DELETE /v1/containers/{id}/acl`, back to the default.
pub(super) async fn container_acl_delete(x: &mut Exec<'_>, id: &str) -> R<()> {
    let ep = km::container::acl::delete::Request::builder()
        .container_id(non_empty(id, "container")?)
        .build()
        .map_err(build_err)?;
    x.send(ep).await
}

/// *Edit Quotas* for Barbican: `PUT /v1/project-quotas/{project}`. Barbican updates
/// only the keys sent; the others keep their value, or the cloud's default when the
/// project had none configured. `values` are already checked by [`quota_update`].
pub(super) async fn project_quota_set(
    x: &mut Exec<'_>,
    project_id: &str,
    values: &std::collections::BTreeMap<String, i64>,
) -> R<()> {
    let mut quotas = km::project_quota::set::ProjectQuotasBuilder::default();
    for (key, v) in values {
        let v = i32::try_from(*v).map_err(|_| AppError::invalid(format!("quota {key} = {v} is not allowed")))?;
        match key.as_str() {
            "secrets" => quotas.secrets(Some(v)),
            "containers" => quotas.containers(Some(v)),
            "orders" => quotas.orders(Some(v)),
            "consumers" => quotas.consumers(Some(v)),
            "cas" => quotas.cas(Some(v)),
            other => return Err(AppError::invalid(format!("unknown quota {other}"))),
        };
    }
    let ep = km::project_quota::set::Request::builder()
        .project_id(project_id)
        .project_quotas(quotas.build().map_err(build_err)?)
        .build()
        .map_err(build_err)?;
    x.send(ep).await
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    // --- Key Manager

    #[tokio::test]
    async fn orders_send_barbicans_body_and_mask_the_passphrase() {
        let key = OrderSpec {
            order_type: id("key"),
            name: Some(id("db-key")),
            bit_length: 256,
            mode: Some(id("cbc")),
            expiration: Some(id("2027-01-01T00:00:00")),
            passphrase: None,
        };
        let r = dry(OsAction::OrderCreate(key)).await;
        assert_eq!(
            (r[0].service.as_str(), r[0].method.as_str(), r[0].path.as_str()),
            ("key-manager", "POST", "/orders")
        );
        assert_eq!(
            body(&r[0]),
            json!({"type": "key", "meta": {"name": "db-key", "algorithm": "aes", "bit_length": 256, "mode": "cbc",
                "payload_content_type": "application/octet-stream", "expiration": "2027-01-01T00:00:00"}})
        );
        let pair = OrderSpec {
            order_type: id("asymmetric"),
            name: None,
            bit_length: 2048,
            mode: None,
            expiration: None,
            passphrase: Some(Hidden(id("pw-123"))),
        };
        let r = dry(OsAction::OrderCreate(pair.clone())).await;
        assert_eq!(
            body(&r[0]),
            json!({"type": "asymmetric", "meta": {"algorithm": "rsa", "bit_length": 2048,
                "payload_content_type": "application/octet-stream", "passphrase": "********"}}),
            "the passphrase never shows in the preview"
        );
        assert!(
            !format!("{:?}", OsAction::OrderCreate(pair)).contains("pw-123"),
            "nor in Debug (logs)"
        );
        let bad = OrderSpec {
            order_type: id("key"),
            name: None,
            bit_length: 2048,
            mode: None,
            expiration: None,
            passphrase: None,
        };
        assert!(order_request(&bad).unwrap_err().to_string().contains("bit length"));
        assert!(
            dry_err(OsAction::OrderCreate(bad)).await,
            "the server checks the size too"
        );
        let r = dry(OsAction::OrderDelete { id: id("o1") }).await;
        assert_eq!((r[0].method.as_str(), r[0].path.as_str()), ("DELETE", "/orders/o1"));
    }

    /// The body as it goes on the wire (previews mask the payload).
    fn sent(s: &SecretSpec) -> Value {
        let payload = secret_payload(s).unwrap();
        let ep = secret_request(s, payload.as_ref().map(|p| p.as_str())).unwrap();
        serde_json::from_slice(&ep.body().unwrap().unwrap().1).unwrap()
    }

    fn secret_spec() -> SecretSpec {
        SecretSpec {
            name: Some(id("db-pass")),
            secret_type: id("passphrase"),
            payload: Some(Hidden(id("s3cr3t"))),
            payload_content_type: id("text/plain"),
            algorithm: None,
            bit_length: None,
            mode: None,
            expiration: Some(id("2027-01-01T00:00:00")),
        }
    }

    #[tokio::test]
    async fn store_secret_sends_barbicans_body_and_masks_the_payload() {
        let r = dry(OsAction::SecretCreate(secret_spec())).await;
        assert_eq!(
            (r[0].service.as_str(), r[0].method.as_str(), r[0].path.as_str()),
            ("key-manager", "POST", "/secrets")
        );
        assert_eq!(
            body(&r[0]),
            json!({"name": "db-pass", "secret_type": "passphrase", "payload": "********", "payload_content_type": "text/plain", "expiration": "2027-01-01T00:00:00"}),
            "the preview never shows the payload"
        );
        assert!(
            !format!("{:?}", OsAction::SecretCreate(secret_spec())).contains("s3cr3t"),
            "nor does Debug (logs)"
        );
        assert_eq!(sent(&secret_spec())["payload"], "s3cr3t", "sent as typed");
    }

    #[tokio::test]
    async fn store_secret_binary_payloads_are_base64_and_metadata_only_has_no_content_type() {
        let bin = SecretSpec {
            payload: Some(Hidden(id("AAEC\nAw=="))),
            payload_content_type: id("application/octet-stream"),
            secret_type: id("symmetric"),
            algorithm: Some(id("aes")),
            bit_length: Some(256),
            mode: Some(id("cbc")),
            expiration: None,
            ..secret_spec()
        };
        let b = sent(&bin);
        assert_eq!(
            (b["payload"].as_str(), b["payload_content_encoding"].as_str()),
            (Some("AAECAw=="), Some("base64")),
            "whitespace dropped"
        );
        assert_eq!(
            (b["algorithm"].as_str(), b["bit_length"].as_i64(), b["mode"].as_str()),
            (Some("aes"), Some(256), Some("cbc"))
        );
        let bad = SecretSpec {
            payload: Some(Hidden(id("not base64!"))),
            ..bin.clone()
        };
        assert!(
            dry_err(OsAction::SecretCreate(bad)).await,
            "invalid base64 is refused before sending"
        );
        let empty = sent(&SecretSpec {
            payload: None,
            ..secret_spec()
        });
        assert!(
            empty.get("payload_content_type").is_none(),
            "Barbican refuses a content type without a payload"
        );
        assert!(
            dry_err(OsAction::SecretCreate(SecretSpec {
                secret_type: id("rsa"),
                ..secret_spec()
            }))
            .await,
            "unknown type"
        );
        assert!(
            dry_err(OsAction::SecretCreate(SecretSpec {
                bit_length: Some(0),
                ..secret_spec()
            }))
            .await
        );
    }

    #[tokio::test]
    async fn containers_take_secret_refs_by_role() {
        let cert = |role: &str, s: &str| (id(role), format!("https://kms:9311/v1/secrets/{s}"));
        let r = dry(OsAction::ContainerCreate {
            name: Some(id("web")),
            container_type: id("certificate"),
            secrets: vec![cert("certificate", "s1"), cert("private_key", "s2")],
        })
        .await;
        assert_eq!((r[0].method.as_str(), r[0].path.as_str()), ("POST", "/containers"));
        assert_eq!(
            body(&r[0]),
            json!({"name": "web", "type": "certificate", "secret_refs": [
                {"name": "certificate", "secret_ref": "https://kms:9311/v1/secrets/s1"},
                {"name": "private_key", "secret_ref": "https://kms:9311/v1/secrets/s2"}
            ]})
        );
        let make = |t: &str, s: Vec<(String, String)>| OsAction::ContainerCreate {
            name: None,
            container_type: id(t),
            secrets: s,
        };
        assert!(
            dry_err(make("certificate", vec![cert("private_key", "s2")])).await,
            "a certificate container needs its certificate"
        );
        assert!(
            dry_err(make(
                "certificate",
                vec![cert("certificate", "s1"), cert("certificate", "s3")]
            ))
            .await,
            "one secret per role"
        );
        assert!(
            dry_err(make("rsa", vec![cert("certificate", "s1")])).await,
            "roles follow the type"
        );
        assert!(
            dry_err(make("generic", vec![(id("a"), id("s1"))])).await,
            "a ref, not an ID"
        );
        assert!(
            dry_err(make("generic", vec![cert("a", "../x")])).await,
            "no path tricks in the ref"
        );
        let g = dry(make("generic", vec![cert("anything", "s1")])).await;
        assert!(body(&g[0]).get("name").is_none(), "unnamed");
    }

    #[tokio::test]
    async fn secret_acl_set_and_reset() {
        let u = || vec![id("u1"), id("u2")];
        let r = dry(OsAction::SecretAclSet {
            id: id("s1"),
            project_access: false,
            users: u(),
        })
        .await;
        assert_eq!(
            (r[0].service.as_str(), r[0].method.as_str(), r[0].path.as_str()),
            ("key-manager", "PUT", "/secrets/s1/acl")
        );
        assert_eq!(
            body(&r[0]),
            json!({"read": {"project-access": false, "users": ["u1", "u2"]}}),
            "PUT replaces the whole read ACL"
        );
        let r = dry(OsAction::SecretAclDelete { id: id("s1") }).await;
        assert_eq!(
            (r[0].method.as_str(), r[0].path.as_str()),
            ("DELETE", "/secrets/s1/acl")
        );
        assert!(
            dry_err(OsAction::SecretAclSet {
                id: id("s1"),
                project_access: true,
                users: vec!["u1 u2".into()]
            })
            .await,
            "one ID per entry"
        );
        assert!(
            dry_err(OsAction::SecretAclSet {
                id: id("s1"),
                project_access: true,
                users: vec!["a/b".into()]
            })
            .await
        );
        assert_eq!(
            OsAction::SecretAclDelete { id: id("s1") }.plugins(),
            [Plugin::KeyManager]
        );
        let r = dry(OsAction::ContainerAclSet {
            id: id("c1"),
            project_access: true,
            users: vec![id("u1")],
        })
        .await;
        assert_eq!(
            (r[0].method.as_str(), r[0].path.as_str()),
            ("PUT", "/containers/c1/acl")
        );
        assert_eq!(body(&r[0]), json!({"read": {"project-access": true, "users": ["u1"]}}));
        let r = dry(OsAction::ContainerAclDelete { id: id("c1") }).await;
        assert_eq!(
            (r[0].method.as_str(), r[0].path.as_str()),
            ("DELETE", "/containers/c1/acl")
        );
        assert!(
            dry_err(OsAction::ContainerAclSet {
                id: id("c1"),
                project_access: true,
                users: vec!["u1,u2".into()]
            })
            .await
        );
    }

    #[tokio::test]
    async fn deleting_secrets_and_containers() {
        let r = dry(OsAction::SecretDelete { id: id("s1") }).await;
        assert_eq!(
            (r[0].service.as_str(), r[0].method.as_str(), r[0].path.as_str()),
            ("key-manager", "DELETE", "/secrets/s1")
        );
        let r = dry(OsAction::ContainerDelete { id: id("c1") }).await;
        assert_eq!((r[0].method.as_str(), r[0].path.as_str()), ("DELETE", "/containers/c1"));
        assert_eq!(OsAction::SecretDelete { id: id("s1") }.plugins(), [Plugin::KeyManager]);
    }
}
