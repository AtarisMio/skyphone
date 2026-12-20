use std::env;
use std::fmt;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{bail, Context, Result};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

pub const CLIENT_ID: &str = "app_EMoamEEZ73f0CkXaXp7hrann";
pub const DEFAULT_AUTHORIZE_URL: &str = "https://auth.openai.com/oauth/authorize";
pub const DEFAULT_TOKEN_URL: &str = "https://auth.openai.com/oauth/token";
pub const DEFAULT_CALLBACK_PORT: u16 = 1455;
pub const OAUTH_SCOPE: &str = "openid profile email offline_access";
const REFRESH_SKEW_SECS: i64 = 60;

#[derive(Clone, Serialize, Deserialize)]
pub struct AuthCredentials {
    pub access_token: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refresh_token: Option<String>,
    pub account_id: String,
    pub expires_at: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan_type: Option<String>,
}

impl fmt::Debug for AuthCredentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AuthCredentials")
            .field("access_token", &"[REDACTED]")
            .field(
                "refresh_token",
                &self.refresh_token.as_ref().map(|_| "[REDACTED]"),
            )
            .field("account_id", &self.account_id)
            .field("expires_at", &self.expires_at)
            .field("plan_type", &self.plan_type)
            .finish()
    }
}

impl AuthCredentials {
    pub fn is_expired(&self, now_unix: i64) -> bool {
        self.expires_at > 0 && now_unix >= self.expires_at - REFRESH_SKEW_SECS
    }
}

pub fn plan_warning(creds: &AuthCredentials) -> Option<String> {
    let plan_label = creds.plan_type.as_deref().unwrap_or("unknown");
    let supported = creds
        .plan_type
        .as_deref()
        .map(|p| matches!(p.trim().to_ascii_lowercase().as_str(), "pro" | "promax"))
        .unwrap_or(false);
    if supported {
        None
    } else {
        Some(format!(
            "ChatGPT plan '{plan_label}' may not include Skydive computer-use access; \
             Pro/ProMax is required (Plus currently returns HTTP 403)."
        ))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JwtProfile {
    pub account_id: Option<String>,
    pub plan_type: Option<String>,
    pub exp: Option<i64>,
}

pub fn now_unix_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

pub fn default_auth_file() -> Result<PathBuf> {
    if let Ok(p) = env::var("SKYPHONE_AUTH_FILE") {
        if !p.trim().is_empty() {
            return Ok(PathBuf::from(p));
        }
    }
    let home = env::home_dir().context("could not determine home directory")?;
    Ok(home.join(".skyphone").join("auth.json"))
}

pub fn codex_auth_path() -> PathBuf {
    let base = env::var_os("CODEX_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| env::home_dir().unwrap_or_default().join(".codex"));
    base.join("auth.json")
}

pub fn generate_pkce() -> (String, String) {
    let mut verifier_bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut verifier_bytes);
    let verifier = URL_SAFE_NO_PAD.encode(verifier_bytes);
    let challenge = pkce_challenge(&verifier);
    (verifier, challenge)
}

pub fn pkce_challenge(verifier: &str) -> String {
    let digest = Sha256::digest(verifier.as_bytes());
    URL_SAFE_NO_PAD.encode(digest)
}

pub fn generate_state() -> String {
    let mut bytes = [0u8; 16];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn build_authorize_url(
    authorize_endpoint: &str,
    redirect_uri: &str,
    challenge: &str,
    state: &str,
) -> String {
    let mut params = Vec::new();
    for (k, v) in [
        ("response_type", "code"),
        ("client_id", CLIENT_ID),
        ("redirect_uri", redirect_uri),
        ("scope", OAUTH_SCOPE),
        ("code_challenge", challenge),
        ("code_challenge_method", "S256"),
        ("id_token_add_issuer", "true"),
        ("state", state),
    ] {
        params.push(format!("{}={}", k, url_encode(v)));
    }
    format!("{authorize_endpoint}?{}", params.join("&"))
}

fn url_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn url_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                    if let Ok(v) = u8::from_str_radix(hex, 16) {
                        out.push(v);
                        i += 3;
                        continue;
                    }
                }
                out.push(bytes[i]);
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn parse_jwt_profile(token: &str) -> Option<JwtProfile> {
    let mut parts = token.split('.');
    let _header = parts.next()?;
    let payload = parts.next()?;
    let _sig = parts.next()?;
    let mut padded = payload.to_owned();
    while padded.len() % 4 != 0 {
        padded.push('=');
    }
    let decoded = URL_SAFE_NO_PAD
        .decode(payload)
        .or_else(|_| base64::engine::general_purpose::URL_SAFE.decode(&padded))
        .ok()?;
    let json: serde_json::Value = serde_json::from_slice(&decoded).ok()?;
    let auth = json.get("https://api.openai.com/auth");
    let account_id = auth
        .and_then(|a| a.get("chatgpt_account_id"))
        .and_then(|v| v.as_str())
        .map(str::to_owned);
    let plan_type = auth
        .and_then(|a| a.get("chatgpt_plan_type"))
        .and_then(|v| v.as_str())
        .map(str::to_owned);
    let exp = json.get("exp").and_then(|v| v.as_i64());
    Some(JwtProfile {
        account_id,
        plan_type,
        exp,
    })
}

pub fn save_credentials(path: &Path, creds: &AuthCredentials) -> Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .with_context(|| format!("failed to create {}", parent.display()))?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = fs::set_permissions(parent, fs::Permissions::from_mode(0o700));
            }
        }
    }
    let mut body = serde_json::to_vec_pretty(creds)?;
    body.push(b'\n');
    let file_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("auth.json");
    let tmp_path = path.with_file_name(format!(".{file_name}.tmp-{}", std::process::id()));

    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&tmp_path)
            .with_context(|| format!("failed to write {}", tmp_path.display()))?;
        file.write_all(&body)?;
        file.sync_all()?;
        file.set_permissions(fs::Permissions::from_mode(0o600))?;
    }
    #[cfg(not(unix))]
    {
        let mut file = fs::File::create(&tmp_path)?;
        file.write_all(&body)?;
        file.sync_all()?;
    }

    fs::rename(&tmp_path, path).with_context(|| {
        format!(
            "failed to move {} into {}",
            tmp_path.display(),
            path.display()
        )
    })?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

pub fn load_credentials(path: &Path) -> Result<AuthCredentials> {
    let raw = fs::read_to_string(path).with_context(|| {
        format!(
            "failed to read {}. Run `skyphone login` first.",
            path.display()
        )
    })?;
    parse_credentials_json(&raw).with_context(|| format!("invalid auth JSON in {}", path.display()))
}

pub fn parse_credentials_json(raw: &str) -> Result<AuthCredentials> {
    let v: serde_json::Value = serde_json::from_str(raw).context("malformed JSON")?;
    let tokens = v.get("tokens").unwrap_or(&v);
    let access_token = tokens
        .get("access_token")
        .and_then(|t| t.as_str())
        .filter(|s| !s.is_empty())
        .context("missing access_token")?
        .to_owned();
    let refresh_token = tokens
        .get("refresh_token")
        .and_then(|t| t.as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let id_token = tokens
        .get("id_token")
        .and_then(|t| t.as_str())
        .unwrap_or("");
    let access_profile = parse_jwt_profile(&access_token);
    let id_profile = parse_jwt_profile(id_token);
    let account_id = tokens
        .get("account_id")
        .and_then(|t| t.as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .or_else(|| access_profile.as_ref().and_then(|p| p.account_id.clone()))
        .or_else(|| id_profile.as_ref().and_then(|p| p.account_id.clone()))
        .context("missing account_id (and none found in token claims)")?;
    let plan_type = tokens
        .get("plan_type")
        .and_then(|t| t.as_str())
        .map(str::to_owned)
        .or_else(|| access_profile.as_ref().and_then(|p| p.plan_type.clone()))
        .or_else(|| id_profile.as_ref().and_then(|p| p.plan_type.clone()));
    let expires_at = tokens
        .get("expires_at")
        .and_then(|t| t.as_i64())
        .or_else(|| access_profile.as_ref().and_then(|p| p.exp))
        .or_else(|| id_profile.as_ref().and_then(|p| p.exp))
        .unwrap_or(0);
    Ok(AuthCredentials {
        access_token,
        refresh_token,
        account_id,
        expires_at,
        plan_type,
    })
}

#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: String,
    #[serde(default)]
    refresh_token: Option<String>,
    #[serde(default)]
    id_token: Option<String>,
    #[serde(default)]
    expires_in: Option<i64>,
}

fn credentials_from_token_response(
    resp: TokenResponse,
    previous_refresh: Option<String>,
    previous_account: Option<String>,
) -> Result<AuthCredentials> {
    let now = now_unix_secs();
    let access_profile = parse_jwt_profile(&resp.access_token);
    let id_profile = resp.id_token.as_deref().and_then(parse_jwt_profile);
    let account_id = access_profile
        .as_ref()
        .and_then(|p| p.account_id.clone())
        .or_else(|| id_profile.as_ref().and_then(|p| p.account_id.clone()))
        .or(previous_account)
        .context("OAuth token response did not contain chatgpt_account_id")?;
    let plan_type = access_profile
        .as_ref()
        .and_then(|p| p.plan_type.clone())
        .or_else(|| id_profile.as_ref().and_then(|p| p.plan_type.clone()));
    let expires_at = resp
        .expires_in
        .map(|secs| now + secs)
        .or_else(|| access_profile.as_ref().and_then(|p| p.exp))
        .or_else(|| id_profile.as_ref().and_then(|p| p.exp))
        .unwrap_or(now + 3600);
    Ok(AuthCredentials {
        access_token: resp.access_token,
        refresh_token: resp.refresh_token.or(previous_refresh),
        account_id,
        expires_at,
        plan_type,
    })
}

#[derive(Debug, Clone)]
pub struct OAuthConfig {
    pub authorize_url: String,
    pub token_url: String,
    pub callback_port: u16,
}

impl Default for OAuthConfig {
    fn default() -> Self {
        Self {
            authorize_url: DEFAULT_AUTHORIZE_URL.to_owned(),
            token_url: DEFAULT_TOKEN_URL.to_owned(),
            callback_port: DEFAULT_CALLBACK_PORT,
        }
    }
}

pub async fn login_browser(auth_file: &Path, config: &OAuthConfig) -> Result<AuthCredentials> {
    let listener = TcpListener::bind(("127.0.0.1", config.callback_port))
        .await
        .with_context(|| {
            format!(
                "failed to bind 127.0.0.1:{} for OAuth callback (is another login in progress?)",
                config.callback_port
            )
        })?;
    let port = listener.local_addr()?.port();
    let redirect_uri = format!("http://localhost:{port}/auth/callback");
    let (verifier, challenge) = generate_pkce();
    let state = generate_state();
    let url = build_authorize_url(&config.authorize_url, &redirect_uri, &challenge, &state);

    println!("Opening browser to sign in with ChatGPT...");
    println!("If the browser does not open, visit:\n  {url}\n");
    let _ = open_browser(&url);

    let code = wait_for_callback(&listener, &state, Duration::from_secs(180)).await?;
    let creds =
        exchange_authorization_code(&config.token_url, &code, &redirect_uri, &verifier).await?;
    save_credentials(auth_file, &creds)?;
    Ok(creds)
}

pub async fn wait_for_callback(
    listener: &TcpListener,
    expected_state: &str,
    timeout: Duration,
) -> Result<String> {
    let deadline = tokio::time::Instant::now() + timeout;
    loop {
        let (mut stream, _) = tokio::time::timeout_at(deadline, listener.accept())
            .await
            .context("timed out waiting for OAuth browser callback")??;
        let mut buf = vec![0u8; 8192];
        let n = tokio::time::timeout_at(deadline, stream.read(&mut buf)).await??;
        let req = String::from_utf8_lossy(&buf[..n]);
        let first_line = req.lines().next().unwrap_or("");
        let mut parts = first_line.split_whitespace();
        let method = parts.next().unwrap_or("");
        let target = parts.next().unwrap_or("");
        if target.starts_with("/favicon.ico") {
            let _ = stream
                .write_all(b"HTTP/1.1 204 No Content\r\nContent-Length: 0\r\n\r\n")
                .await;
            continue;
        }
        if method != "GET" || !target.starts_with("/auth/callback") {
            let body = "Not found";
            let resp = format!(
                "HTTP/1.1 404 Not Found\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(resp.as_bytes()).await;
            continue;
        }
        let query = target.split_once('?').map(|(_, q)| q).unwrap_or("");
        let mut code = None;
        let mut state = None;
        let mut error = None;
        for pair in query.split('&') {
            if let Some((k, v)) = pair.split_once('=') {
                match k {
                    "code" => code = Some(url_decode(v)),
                    "state" => state = Some(url_decode(v)),
                    "error" => error = Some(url_decode(v)),
                    _ => {}
                }
            }
        }
        if let Some(err) = error {
            let _ = write_callback_html(
                &mut stream,
                400,
                "Sign-in failed",
                "Authorization was denied.",
            )
            .await;
            bail!("OAuth authorization failed: {err}");
        }
        let (Some(code), Some(state)) = (code, state) else {
            let _ = write_callback_html(
                &mut stream,
                400,
                "Invalid callback",
                "Missing code or state.",
            )
            .await;
            bail!("OAuth callback missing code or state");
        };
        if state != expected_state {
            let _ = write_callback_html(
                &mut stream,
                400,
                "State mismatch",
                "Invalid OAuth state; please retry skyphone login.",
            )
            .await;
            bail!("OAuth state mismatch");
        }
        write_callback_html(
            &mut stream,
            200,
            "Signed in to skyphone",
            "You can close this tab and return to your terminal.",
        )
        .await?;
        return Ok(code);
    }
}

async fn write_callback_html(
    stream: &mut tokio::net::TcpStream,
    status: u16,
    title: &str,
    detail: &str,
) -> Result<()> {
    let body = format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><title>{title}</title>\
         <style>body{{font-family:system-ui,sans-serif;display:grid;place-items:center;height:90vh;background:#0f172a;color:#f8fafc}}\
         div{{text-align:center}}h1{{font-weight:600}}</style></head><body><div><h1>{title}</h1><p>{detail}</p></div></body></html>"
    );
    let reason = if status == 200 { "OK" } else { "Bad Request" };
    let resp = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(resp.as_bytes()).await?;
    stream.flush().await?;
    Ok(())
}

fn open_browser(url: &str) -> Result<()> {
    #[cfg(target_os = "macos")]
    let mut cmd = std::process::Command::new("open");
    #[cfg(target_os = "macos")]
    let cmd = cmd.arg(url);

    #[cfg(target_os = "linux")]
    let mut cmd = std::process::Command::new("xdg-open");
    #[cfg(target_os = "linux")]
    let cmd = cmd.arg(url);

    #[cfg(target_os = "windows")]
    let mut cmd = std::process::Command::new("cmd");
    #[cfg(target_os = "windows")]
    let cmd = cmd.args(["/C", "start", "", url]);

    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .context("failed to launch system browser")?;
    Ok(())
}

pub async fn refresh_credentials(
    auth_file: &Path,
    creds: &AuthCredentials,
    token_url: &str,
) -> Result<AuthCredentials> {
    let refresh_token = creds
        .refresh_token
        .as_deref()
        .context("credentials expired and no refresh_token is available; run `skyphone login`")?;
    let client = crate::http::build_http_client()?;
    let resp = client
        .post(token_url)
        .form(&[
            ("grant_type", "refresh_token"),
            ("client_id", CLIENT_ID),
            ("refresh_token", refresh_token),
        ])
        .send()
        .await
        .context("token refresh request failed")?;
    if !resp.status().is_success() {
        bail!(
            "token refresh failed with HTTP {}. Please run `skyphone login` again.",
            resp.status()
        );
    }
    let token_resp: TokenResponse = resp.json().await.context("invalid refresh response")?;
    let updated = credentials_from_token_response(
        token_resp,
        Some(refresh_token.to_owned()),
        Some(creds.account_id.clone()),
    )?;
    save_credentials(auth_file, &updated)?;
    Ok(updated)
}

pub async fn ensure_valid_credentials(
    auth_file: &Path,
    token_url: &str,
) -> Result<AuthCredentials> {
    let creds = load_credentials(auth_file)?;
    if creds.is_expired(now_unix_secs()) {
        tracing::info!("access token expired or near expiry; refreshing");
        return refresh_credentials(auth_file, &creds, token_url).await;
    }
    Ok(creds)
}

pub fn parse_manual_callback_input(input: &str, expected_state: &str) -> Result<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        bail!("no authorization code provided");
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        let query = trimmed.split_once('?').map(|(_, q)| q).unwrap_or("");
        let mut code = None;
        let mut state = None;
        let mut error = None;
        for pair in query.split('&') {
            if let Some((k, v)) = pair.split_once('=') {
                match k {
                    "code" => code = Some(url_decode(v)),
                    "state" => state = Some(url_decode(v)),
                    "error" => error = Some(url_decode(v)),
                    _ => {}
                }
            }
        }
        if let Some(err) = error {
            bail!("OAuth authorization failed: {err}");
        }
        if let Some(s) = state {
            if s != expected_state {
                bail!("OAuth state mismatch; copy the full redirect URL from this login attempt");
            }
        }
        let code = code
            .filter(|c| !c.is_empty())
            .context("callback URL missing code")?;
        return Ok(code);
    }
    Ok(trimmed.to_owned())
}

pub async fn exchange_authorization_code(
    token_url: &str,
    code: &str,
    redirect_uri: &str,
    verifier: &str,
) -> Result<AuthCredentials> {
    let client = crate::http::build_http_client()?;
    let resp = client
        .post(token_url)
        .form(&[
            ("grant_type", "authorization_code"),
            ("client_id", CLIENT_ID),
            ("code", code),
            ("redirect_uri", redirect_uri),
            ("code_verifier", verifier),
        ])
        .send()
        .await
        .context("OAuth token exchange request failed")?;
    if !resp.status().is_success() {
        bail!("OAuth token exchange failed with HTTP {}", resp.status());
    }
    let token_resp: TokenResponse = resp.json().await.context("invalid OAuth token response")?;
    credentials_from_token_response(token_resp, None, None)
}

pub async fn login_manual(auth_file: &Path, config: &OAuthConfig) -> Result<AuthCredentials> {
    use std::io::BufRead;

    let redirect_uri = format!("http://localhost:{}/auth/callback", config.callback_port);
    let (verifier, challenge) = generate_pkce();
    let state = generate_state();
    let url = build_authorize_url(&config.authorize_url, &redirect_uri, &challenge, &state);
    println!("Open this URL in a browser on any machine to sign in with ChatGPT:\n\n  {url}\n");
    println!(
        "After signing in, the browser will redirect to localhost (the page may fail to load). \
         Copy the full URL from the address bar (or just the code= value) and paste it below:"
    );
    let mut line = String::new();
    std::io::stdin()
        .lock()
        .read_line(&mut line)
        .context("failed to read authorization callback from stdin")?;
    let code = parse_manual_callback_input(&line, &state)?;
    let creds =
        exchange_authorization_code(&config.token_url, &code, &redirect_uri, &verifier).await?;
    save_credentials(auth_file, &creds)?;
    Ok(creds)
}

pub async fn import_codex(source: Option<&Path>, dest: &Path) -> Result<AuthCredentials> {
    let src = match source {
        Some(p) if !p.as_os_str().is_empty() => p.to_path_buf(),
        _ => codex_auth_path(),
    };
    let raw = fs::read_to_string(&src)
        .with_context(|| format!("failed to read Codex credentials at {}", src.display()))?;
    let creds = parse_credentials_json(&raw)
        .with_context(|| format!("unsupported Codex auth format in {}", src.display()))?;
    save_credentials(dest, &creds)?;
    Ok(creds)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_jwt() -> String {
        let header = URL_SAFE_NO_PAD.encode(br#"{"alg":"RS256","typ":"JWT"}"#);
        let payload = URL_SAFE_NO_PAD.encode(
            serde_json::to_vec(&serde_json::json!({
                "exp": 1_900_000_000,
                "https://api.openai.com/auth": {
                    "chatgpt_account_id": "acct-test-123",
                    "chatgpt_plan_type": "promax"
                }
            }))
            .unwrap(),
        );
        format!("{header}.{payload}.sig")
    }

    #[test]
    fn pkce_rfc7636_vector_and_state() {
        assert_eq!(
            pkce_challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
        let (v, c) = generate_pkce();
        assert!(v.len() >= 43);
        assert_eq!(pkce_challenge(&v), c);
        let s1 = generate_state();
        let s2 = generate_state();
        assert_eq!(s1.len(), 32);
        assert_ne!(s1, s2);

        let url = build_authorize_url(
            DEFAULT_AUTHORIZE_URL,
            "http://localhost:1455/auth/callback",
            &c,
            &s1,
        );
        assert!(url.starts_with("https://auth.openai.com/oauth/authorize?"));
        assert!(url.contains("client_id=app_EMoamEEZ73f0CkXaXp7hrann"));
        assert!(url.contains("redirect_uri=http%3A%2F%2Flocalhost%3A1455%2Fauth%2Fcallback"));
        assert!(url.contains("scope=openid%20profile%20email%20offline_access"));
        assert!(url.contains("code_challenge_method=S256"));
        assert!(url.contains(&format!("state={s1}")));
    }

    #[test]
    fn parses_jwt_and_flat_or_codex_credentials() {
        let jwt = synthetic_jwt();
        let profile = parse_jwt_profile(&jwt).unwrap();
        assert_eq!(profile.account_id.as_deref(), Some("acct-test-123"));
        assert_eq!(profile.plan_type.as_deref(), Some("promax"));
        assert_eq!(profile.exp, Some(1_900_000_000));

        let flat = format!(r#"{{"access_token":"{jwt}","account_id":"acct-flat"}}"#);
        let c = parse_credentials_json(&flat).unwrap();
        assert_eq!(c.account_id, "acct-flat");
        assert_eq!(c.expires_at, 1_900_000_000);

        let codex = format!(
            r#"{{"tokens":{{"access_token":"{jwt}","refresh_token":"rt-secret","account_id":"acct-nested"}},"last_refresh":"2026-01-01T00:00:00Z"}}"#
        );
        let c2 = parse_credentials_json(&codex).unwrap();
        assert_eq!(c2.account_id, "acct-nested");
        assert_eq!(c2.plan_type.as_deref(), Some("promax"));
        assert_eq!(c2.refresh_token.as_deref(), Some("rt-secret"));

        let dbg = format!("{c2:?}");
        assert!(!dbg.contains("rt-secret"));
        assert!(!dbg.contains(&jwt));
    }

    #[cfg(unix)]
    #[test]
    fn saves_credentials_with_0600_permissions() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("auth.json");
        let creds = parse_credentials_json(&format!(
            r#"{{"access_token":"{}","refresh_token":"rt","account_id":"a1"}}"#,
            synthetic_jwt()
        ))
        .unwrap();
        save_credentials(&path, &creds).unwrap();
        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        let parent_mode = fs::metadata(path.parent().unwrap())
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(parent_mode, 0o700);
        let loaded = load_credentials(&path).unwrap();
        assert_eq!(loaded.account_id, "a1");
    }

    #[test]
    fn parses_manual_callback_url_or_raw_code() {
        assert_eq!(
            parse_manual_callback_input(
                "http://localhost:1455/auth/callback?code=my%20code&state=st-1",
                "st-1"
            )
            .unwrap(),
            "my code"
        );
        assert_eq!(
            parse_manual_callback_input("  raw-code-123 \n", "st-1").unwrap(),
            "raw-code-123"
        );
        assert!(parse_manual_callback_input(
            "http://localhost:1455/auth/callback?code=abc&state=wrong",
            "st-1"
        )
        .is_err());
        assert!(parse_manual_callback_input(
            "http://localhost:1455/auth/callback?error=access_denied&state=st-1",
            "st-1"
        )
        .is_err());
        assert!(parse_manual_callback_input("   ", "st-1").is_err());
    }

    #[tokio::test]
    async fn oauth_callback_validates_state() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let waiter = tokio::spawn(async move {
            wait_for_callback(&listener, "expected-state", Duration::from_secs(5)).await
        });
        let mut bad = tokio::net::TcpStream::connect(addr).await.unwrap();
        bad.write_all(
            b"GET /auth/callback?code=abc&state=wrong HTTP/1.1\r\nHost: localhost\r\n\r\n",
        )
        .await
        .unwrap();
        let mut resp = Vec::new();
        bad.read_to_end(&mut resp).await.unwrap();
        assert!(String::from_utf8_lossy(&resp).contains("400"));
        assert!(waiter.await.unwrap().is_err());

        let listener2 = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr2 = listener2.local_addr().unwrap();
        let waiter2 = tokio::spawn(async move {
            wait_for_callback(&listener2, "good-state", Duration::from_secs(5)).await
        });
        let mut ok = tokio::net::TcpStream::connect(addr2).await.unwrap();
        ok.write_all(
            b"GET /auth/callback?code=mycode&state=good-state HTTP/1.1\r\nHost: localhost\r\n\r\n",
        )
        .await
        .unwrap();
        let mut resp2 = Vec::new();
        ok.read_to_end(&mut resp2).await.unwrap();
        assert!(String::from_utf8_lossy(&resp2).contains("200 OK"));
        assert_eq!(waiter2.await.unwrap().unwrap(), "mycode");
    }
}
