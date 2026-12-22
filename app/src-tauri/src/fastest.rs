//! A plan label or decoded JWT is never an entitlement. Only the fixed ChatGPT
//! backend can issue a result, and only for the account used by the handshake.
use crate::error::AppError;
use reqwest::Client;
use serde_json::Value;
use skyphone::auth::{
    load_credentials, now_unix_secs, parse_jwt_profile, request_refreshed_credentials,
    save_credentials, AuthCredentials, DEFAULT_TOKEN_URL,
};
use skyphone::skydive::handshake::ULTRAFAST_MODEL;
use std::{
    path::Path,
    time::{Duration, Instant},
};

pub const REMOTE: &str = "https://chatgpt.com/realtime/sd";
const USAGE: &str = "https://chatgpt.com/backend-api/wham/usage";
const ACCOUNTS: &str = "https://chatgpt.com/backend-api/wham/accounts/check";
const LIFETIME: Duration = Duration::from_secs(90);

pub fn is_fastest(model: &str) -> bool {
    model.trim().eq_ignore_ascii_case(ULTRAFAST_MODEL)
}

fn unknown() -> AppError {
    AppError::new("fastest_unknown")
}

fn client() -> Result<Client, AppError> {
    skyphone::http::http_client_builder()
        .map_err(|_| unknown())?
        .redirect(reqwest::redirect::Policy::none())
        .https_only(true)
        .build()
        .map_err(|_| unknown())
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Plan {
    Max,
    Other(String),
    #[default]
    Unknown,
}

// OpenAI Codex backend-client/src/types.rs (AccountEntry, ChatGptAccountInfo)
// and codex-backend-openapi-models/src/models/rate_limit_status_payload.rs.
fn classify(account: &Value) -> Plan {
    if account.get("is_deactivated").is_some_and(|v| v != false)
        || account
            .get("can_access_with_session")
            .is_some_and(|v| v != true)
    {
        return Plan::Unknown;
    }
    let Some(plan) = account["plan_type"].as_str() else {
        return Plan::Unknown;
    };
    match plan.to_ascii_lowercase().as_str() {
        "promax" => Plan::Max,
        "guest"
        | "free"
        | "go"
        | "plus"
        | "pro"
        | "prolite"
        | "team"
        | "business"
        | "enterprise"
        | "education"
        | "edu"
        | "free_workspace"
        | "self_serve_business_prolite"
        | "self_serve_business_usage_based"
        | "ent26"
        | "hc_consumption"
        | "law"
        | "finserv"
        | "enterprise_cbp_automation"
        | "enterprise_cbp_usage_based"
        | "quorum"
        | "k12"
        | "edu_plus"
        | "edu_pro"
        | "sci"
        | "sci_plus" => Plan::Other(plan.to_ascii_lowercase()),
        _ => Plan::Unknown,
    }
}

fn inventory(id: &str, response: &Value) -> Plan {
    let matches: Vec<_> = match &response["accounts"] {
        Value::Array(rows) => rows
            .iter()
            .filter(|v| v["id"] == id)
            .map(|v| (v, v))
            .collect(),
        Value::Object(rows) => rows
            .values()
            .filter(|v| v["account"]["account_id"] == id)
            .map(|v| (v, &v["account"]))
            .collect(),
        _ => return Plan::Unknown,
    };
    let [(row, account)] = matches.as_slice() else {
        return Plan::Unknown;
    };
    if row
        .get("can_access_with_session")
        .is_some_and(|v| v != true)
        || row.get("is_deactivated").is_some_and(|v| v != false)
    {
        return Plan::Unknown;
    }
    classify(account)
}

async fn resolve<F: std::future::Future<Output = Option<Value>>>(
    id: &str,
    mut get: impl FnMut(&'static str) -> F,
) -> Plan {
    if id.trim().is_empty() {
        return Plan::Unknown;
    }
    if let Some(usage) = get(USAGE).await {
        if usage["account_id"] == id {
            let plan = classify(&usage);
            if plan != Plan::Unknown {
                return plan;
            }
        }
    }
    get(ACCOUNTS)
        .await
        .map_or(Plan::Unknown, |v| inventory(id, &v))
}

fn usable(creds: &AuthCredentials) -> bool {
    let now = now_unix_secs();
    !creds.account_id.trim().is_empty()
        && creds.expires_at > now
        && !creds.is_expired(now)
        && parse_jwt_profile(&creds.access_token).is_none_or(|profile| {
            profile.account_id.is_none_or(|id| id == creds.account_id)
                && profile.exp.is_none_or(|exp| exp > now)
        })
}

fn current(path: &Path, creds: &AuthCredentials) -> bool {
    load_credentials(path).is_ok_and(|c| {
        c.account_id == creds.account_id
            && c.access_token == creds.access_token
            && c.expires_at == creds.expires_at
    })
}

pub async fn lookup(creds: &AuthCredentials) -> Plan {
    if !usable(creds) {
        return Plan::Unknown;
    }
    let Ok(client) = client() else {
        return Plan::Unknown;
    };
    let client = &client;
    resolve(&creds.account_id, |url| async move {
        let response = client
            .get(url)
            .timeout(Duration::from_secs(5))
            .bearer_auth(&creds.access_token)
            .header("ChatGPT-Account-ID", &creds.account_id)
            .header("Cache-Control", "no-cache")
            .send()
            .await
            .ok()?;
        if response.status() != 200 {
            return None;
        }
        response.json().await.ok()
    })
    .await
}

// Display-only status. Each login or preference change invalidates in-flight
// results. No timer re-fetches the plan, and startup always rechecks it.
#[derive(Default)]
pub struct Status {
    generation: u64,
    identity: Option<(String, String)>,
    requested: bool,
    result: Option<(Instant, Plan)>,
}

impl Status {
    pub fn sync(&mut self, creds: Option<&AuthCredentials>) {
        let identity = creds
            .filter(|c| usable(c))
            .map(|c| (c.account_id.clone(), c.access_token.clone()));
        if self.identity != identity {
            self.generation += 1;
            self.identity = identity;
            self.requested = false;
            self.result = None;
        }
    }
    pub fn begin(&mut self) -> Option<u64> {
        if self.requested || self.identity.is_none() {
            return None;
        }
        self.requested = true;
        Some(self.generation)
    }
    pub fn finish(&mut self, generation: u64, plan: Plan) {
        if generation == self.generation {
            self.result = Some((Instant::now(), plan));
        }
    }
    pub fn displayed(&self) -> Plan {
        self.result
            .as_ref()
            .filter(|(at, _)| at.elapsed() < LIFETIME)
            .map(|(_, plan)| plan.clone())
            .unwrap_or_default()
    }
}

// This one-use receipt lives only in the observer of the session being started.
pub struct Grant {
    account: String,
    token: String,
    issued: Instant,
}

fn issue(path: &Path, creds: &AuthCredentials, plan: Plan) -> Result<Grant, AppError> {
    if !usable(creds) || !current(path, creds) {
        return Err(unknown());
    }
    match plan {
        Plan::Max => Ok(Grant {
            account: creds.account_id.clone(),
            token: creds.access_token.clone(),
            issued: Instant::now(),
        }),
        Plan::Other(_) => Err(AppError::new("fastest_required")),
        Plan::Unknown => Err(unknown()),
    }
}

pub async fn preflight(path: &Path, url: &str) -> Result<Grant, AppError> {
    if url != REMOTE {
        return Err(unknown());
    }
    let creds = session_credentials(path, |c| async move {
        request_refreshed_credentials(&client()?, &c, DEFAULT_TOKEN_URL)
            .await
            .map_err(|_| unknown())
    })
    .await?;
    issue(path, &creds, lookup(&creds).await)
}

async fn session_credentials<F: std::future::Future<Output = Result<AuthCredentials, AppError>>>(
    path: &Path,
    refresh: impl FnOnce(AuthCredentials) -> F,
) -> Result<AuthCredentials, AppError> {
    let mut creds = load_credentials(path).map_err(|_| unknown())?;
    if !usable(&creds) {
        let updated = refresh(creds.clone()).await?;
        if !current(path, &creds) || updated.account_id != creds.account_id || !usable(&updated) {
            return Err(unknown());
        }
        save_credentials(path, &updated).map_err(|_| unknown())?;
        creds = updated;
    }
    Ok(creds)
}

pub async fn authorize(
    path: &Path,
    url: &str,
    creds: &AuthCredentials,
    grant: Option<Grant>,
) -> Result<Client, AppError> {
    if url != REMOTE || !usable(creds) || !current(path, creds) {
        return Err(unknown());
    }
    if let Some(grant) = grant {
        if grant.issued.elapsed() >= LIFETIME
            || grant.account != creds.account_id
            || grant.token != creds.access_token
        {
            return Err(unknown());
        }
    } else {
        // Direct model overrides and manual remote retries have no startup receipt.
        issue(path, creds, lookup(creds).await)?;
    }
    client()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn creds() -> AuthCredentials {
        AuthCredentials {
            access_token: "isolated-fixture".into(),
            refresh_token: None,
            account_id: "a".into(),
            expires_at: now_unix_secs() + 3600,
            plan_type: Some("promax".into()),
            email: Some("promax@example.org".into()),
        }
    }

    #[tokio::test]
    async fn server_sku_and_workspace_are_required_even_when_local_plan_is_max() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("auth.json");
        let c = creds();
        save_credentials(&path, &c).unwrap();
        for sku in ["pro", "prolite", "plus", "free", "team", "promax"] {
            let result = resolve("a", |url| {
                assert_eq!(url, USAGE);
                std::future::ready(Some(
                    json!({"account_id":"a","plan_type":sku,"name":"Pro Max"}),
                ))
            })
            .await;
            assert_eq!(issue(&path, &c, result).is_ok(), sku == "promax");
        }
        for sku in ["unknown", "pro-max", "pro_max", "Pro Max", ""] {
            let result = resolve("a", |_| {
                std::future::ready(Some(json!({"account_id":"a","plan_type":sku})))
            })
            .await;
            assert_eq!(result, Plan::Unknown);
        }
        let offline = resolve("a", |_| std::future::ready(None)).await;
        assert_eq!(
            issue(&path, &c, offline).err().unwrap().code,
            "fastest_unknown"
        );
    }

    #[tokio::test]
    async fn refresh_inventory_on_missing_or_wrong_identity_reject_ambiguous_and_inactive() {
        for usage in [
            json!({"plan_type":"promax"}),
            json!({"account_id":"b","plan_type":"promax"}),
        ] {
            let mut calls = vec![];
            let result=resolve("a",|url|{
                calls.push(url);
                std::future::ready(Some(if url==USAGE {usage.clone()} else {
                    json!({"accounts":[{"id":"b","plan_type":"promax"},{"id":"a","plan_type":"pro"}]})
                }))
            }).await;
            assert_eq!(calls, [USAGE, ACCOUNTS]);
            assert_eq!(result, Plan::Other("pro".into()));
        }
        assert_eq!(
            inventory(
                "a",
                &json!({"accounts":{"key":{"account":{"account_id":"a","plan_type":"promax"}}}})
            ),
            Plan::Max
        );
        for rows in [
            json!([{"id":"a","plan_type":"promax","is_deactivated":true}]),
            json!([{"id":"a","plan_type":"promax"},{"id":"a","plan_type":"pro"}]),
            json!({"a":{"account":{"account_id":"a","plan_type":"promax"},"can_access_with_session":false}}),
        ] {
            assert_eq!(inventory("a", &json!({"accounts":rows})), Plan::Unknown);
        }
    }

    #[tokio::test]
    async fn grant_bound_to_login_expiry_and_exact_target() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("auth.json");
        let mut c = creds();
        save_credentials(&path, &c).unwrap();
        let grant = || issue(&path, &c, Plan::Max).unwrap();
        assert!(authorize(&path, REMOTE, &c, Some(grant())).await.is_ok());
        for url in [
            "https://chatgpt.com.example.org/realtime/sd",
            "http://chatgpt.com/realtime/sd",
            "https://chatgpt.com/realtime/sd?next=other",
        ] {
            assert!(preflight(&path, url).await.is_err());
            assert!(authorize(&path, url, &c, Some(grant())).await.is_err());
        }
        let mut stale = grant();
        stale.issued -= LIFETIME;
        assert!(authorize(&path, REMOTE, &c, Some(stale)).await.is_err());
        let old = grant();
        c.access_token = "other".into();
        save_credentials(&path, &c).unwrap();
        assert!(authorize(&path, REMOTE, &c, Some(old)).await.is_err());
        c.expires_at = now_unix_secs() - 1;
        save_credentials(&path, &c).unwrap();
        assert!(issue(&path, &c, Plan::Max).is_err());
    }

    #[tokio::test]
    async fn refresh_once_only_if_expired_and_do_not_overwrite_new_login() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("auth.json");
        let mut expired = creds();
        expired.expires_at = now_unix_secs() - 1;
        save_credentials(&path, &expired).unwrap();
        session_credentials(&path, |_| async { Ok(creds()) })
            .await
            .unwrap();
        session_credentials(&path, |_| async {
            panic!("valid credential must not refresh")
        })
        .await
        .unwrap();
        save_credentials(&path, &expired).unwrap();
        let result = session_credentials(&path, |_| async {
            let mut other = creds();
            other.account_id = "b".into();
            save_credentials(&path, &other).unwrap();
            Ok(creds())
        })
        .await;
        assert!(result.is_err());
        assert_eq!(load_credentials(&path).unwrap().account_id, "b");
    }

    #[test]
    fn late_old_account_result_cannot_replace_newer_result_or_authorize_startup() {
        let mut status = Status::default();
        let mut c = creds();
        status.sync(Some(&c));
        let old = status.begin().unwrap();
        assert!(status.begin().is_none());
        c.account_id = "b".into();
        status.sync(Some(&c));
        let new = status.begin().unwrap();
        status.finish(new, Plan::Other("pro".into()));
        status.finish(old, Plan::Max);
        assert_eq!(status.displayed(), Plan::Other("pro".into()));
        c.access_token = "rotated".into();
        status.sync(Some(&c));
        assert_eq!(status.displayed(), Plan::Unknown);
        let new = status.begin().unwrap();
        status.finish(new, Plan::Max);
        status.result.as_mut().unwrap().0 -= LIFETIME;
        assert_eq!(status.displayed(), Plan::Unknown);
        assert!(status.begin().is_none());
        status.sync(None);
        assert!(status.begin().is_none());
    }

    #[test]
    fn effective_model_includes_direct_override() {
        use skyphone::cli::{resolve_model, SpeedTier};
        assert!(is_fastest(&resolve_model(
            SpeedTier::Default,
            Some(" sd-ultrafast ")
        )));
        assert!(is_fastest(&resolve_model(SpeedTier::Ultrafast, None)));
        assert!(!is_fastest(&resolve_model(SpeedTier::Default, None)));
    }
}
