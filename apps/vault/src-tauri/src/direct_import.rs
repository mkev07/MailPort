use std::{
    fs, io,
    os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
    process::Command,
    sync::Mutex,
    time::Duration,
};

use mailport_core::transfer::{package_code, ImportRequest};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State, WebviewWindow};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{UnixListener, UnixStream},
    sync::oneshot,
};

use crate::{receiver_identity::PeerToken, vault};

const READ_LIMIT: u32 = 4096;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(15 * 60);
const ENDPOINT: &str = "direct-import.sock";
const LINK_ENDPOINT: &str = "mailspring-link.sock";
const LINK_REQUEST: &[u8] = b"mailport-link-v1\n";
const LINK_REPLY: &[u8] = b"ready\n";
// Trust comes from the Vault build, never from a name or key supplied by a peer.
const RECEIVER_REQUIREMENT: Option<&str> = option_env!("MAILPORT_DIRECT_RECEIVER_REQUIREMENT");

// This pin is for a dedicated packaged main process, never a generic Electron
// helper. Manual renderer requests cannot opt into automatic approval.
const AUTO_ENDPOINT: &str = "mailspring-auto.sock";
const AUTO_REQUEST: &[u8] = b"mailport-auto-v1\n";
const SHOW_REQUEST: &[u8] = b"mailport-show-v1\n";
const AUTO_PIN: Option<&str> = option_env!("MAILPORT_MAILSPRING_APP_REQUIREMENT");

fn automatic_requirement() -> Option<String> {
    let pin = AUTO_PIN.filter(|pin| !pin.trim().is_empty())?;
    Some(format!(
        r#"identifier "org.mailport.mailspring-preview" and ({pin})"#
    ))
}

#[derive(Default)]
pub struct DirectImport(
    Mutex<Option<Pending>>,
    Mutex<Option<Receipt>>,
    Mutex<Option<tokio::task::AbortHandle>>,
    tokio::sync::Mutex<()>,
);

struct Receipt {
    id: String,
    package: String,
    total: usize,
    status: ImportStatus,
    automatic: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Outcome {
    Saved,
    NeedsSignIn,
    Failed,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportStatus {
    state: &'static str,
    saved: usize,
    needs_sign_in: usize,
    failed: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    outcomes: Option<Vec<Outcome>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ReceiverResult {
    saved: usize,
    needs_sign_in: usize,
    failed: usize,
    outcomes: Option<Vec<Outcome>>,
}

impl ReceiverResult {
    fn status(self, total: usize) -> io::Result<ImportStatus> {
        if self
            .saved
            .checked_add(self.needs_sign_in)
            .and_then(|n| n.checked_add(self.failed))
            != Some(total)
        {
            return Err(io::Error::other("Invalid result count"));
        }
        if let Some(items) = &self.outcomes {
            if items.len() != total
                || items.iter().filter(|&&item| item == Outcome::Saved).count() != self.saved
                || items
                    .iter()
                    .filter(|&&item| item == Outcome::NeedsSignIn)
                    .count()
                    != self.needs_sign_in
            {
                return Err(io::Error::other("Inconsistent per-account results"));
            }
        }
        Ok(ImportStatus {
            outcomes: self.outcomes,
            state: if self.failed > 0 || self.needs_sign_in > 0 {
                "attention"
            } else {
                "complete"
            },
            saved: self.saved,
            needs_sign_in: self.needs_sign_in,
            failed: self.failed,
        })
    }
}

struct Pending {
    id: String,
    request: Option<ImportRequest>,
    receiver_verified: bool,
    automatic: bool,
    reply: oneshot::Sender<Delivery>,
}

impl Pending {
    fn take_verified_request(
        &mut self,
        verified_code: &str,
    ) -> Result<ImportRequest, &'static str> {
        let request = self
            .request
            .as_ref()
            .ok_or("The import request has closed.")?;
        if self.automatic {
            if !self.receiver_verified || !verified_code.is_empty() {
                return Err("The verified connection is unavailable.");
            }
        } else if request.verification_code() != verified_code.trim().to_ascii_uppercase() {
            return Err(
                "That request code doesn’t match Mailspring. Check the code and try again.",
            );
        }
        self.request.take().ok_or("The import request has closed.")
    }
}

struct Delivery {
    package: String,
    total: usize,
    written: oneshot::Sender<()>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirectRequest {
    id: String,
    accounts: Vec<(String, String)>,
    receiver_verified: bool,
    automatic: bool,
}

pub fn start(app: &AppHandle) -> io::Result<()> {
    let dir = app.path().app_data_dir().map_err(io::Error::other)?;
    let uid = fs::metadata(&dir)?.uid();
    let path = dir.join(ENDPOINT);
    if let Ok(existing) = fs::symlink_metadata(&path) {
        if !existing.file_type().is_socket() || existing.uid() != uid {
            return Err(io::Error::other("Unexpected direct import socket path"));
        }
        if std::os::unix::net::UnixStream::connect(&path).is_ok() {
            return Err(io::Error::other("Direct import socket is already active"));
        }
        fs::remove_file(&path)?;
    }
    let listener = std::os::unix::net::UnixListener::bind(&path)?;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
    listener.set_nonblocking(true)?;
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let Ok(listener) = UnixListener::from_std(listener) else {
            return;
        };
        while let Ok((stream, _)) = listener.accept().await {
            // Only one handoff can be active. Bound the listen backlog and avoid
            // creating unbounded readers for competing connections.
            if stream.peer_cred().is_ok_and(|peer| peer.uid() == uid) {
                let _ = handle(&app, stream, false, None).await;
            }
        }
    });
    Ok(())
}

async fn read_request(stream: &mut UnixStream) -> io::Result<ImportRequest> {
    let len = stream.read_u32().await?;
    if len == 0 || len > READ_LIMIT {
        return Err(io::Error::other("Invalid request length"));
    }
    let mut bytes = vec![0; len as usize];
    stream.read_exact(&mut bytes).await?;
    std::str::from_utf8(&bytes)
        .map_err(io::Error::other)
        .and_then(|text| ImportRequest::parse(text).map_err(io::Error::other))
}

async fn handle(
    app: &AppHandle,
    mut stream: UnixStream,
    automatic: bool,
    ready: Option<oneshot::Sender<()>>,
) -> io::Result<()> {
    let auto_pin = automatic_requirement();
    let requirement = if automatic {
        Some(
            auto_pin
                .as_deref()
                .ok_or_else(|| io::Error::other("No receiver pin"))?,
        )
    } else {
        RECEIVER_REQUIREMENT
    };
    let request = tokio::time::timeout(
        Duration::from_secs(if automatic { 12 } else { 3 }),
        read_request(&mut stream),
    )
    .await??;
    if request.client_name != "Mailspring" {
        return Err(io::Error::other("Unsupported import client"));
    }

    let peer = PeerToken::read(&stream);
    let receiver_verified = match (peer.as_ref(), requirement) {
        (Some(peer), Some(requirement)) => peer.satisfies(requirement),
        _ => false,
    };
    if requirement.is_some() && !receiver_verified {
        return Err(io::Error::other("Untrusted direct import receiver"));
    }

    let state = app.state::<DirectImport>();
    let id = uuid::Uuid::new_v4().to_string();
    let (reply, response) = oneshot::channel();
    {
        let mut active = state
            .0
            .lock()
            .map_err(|_| io::Error::other("Direct import unavailable"))?;
        if active.is_some() {
            return Err(io::Error::other("Another transfer is in progress"));
        }
        *active = Some(Pending {
            id: id.clone(),
            request: Some(request),
            receiver_verified,
            automatic,
            reply,
        });
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
    }
    if let Some(ready) = ready {
        let _ = ready.send(());
    }
    let result = tokio::select! {
        result = tokio::time::timeout(REQUEST_TIMEOUT, response) => result.ok().and_then(|reply| reply.ok()),
        _ = stream.read_u8() => None,
    };
    if let Ok(mut pending) = state.0.lock() {
        if pending.as_ref().is_some_and(|value| value.id == id) {
            *pending = None;
        }
    }
    if let Some(Delivery {
        package,
        total,
        written,
    }) = result
    {
        if receiver_verified
            && !peer
                .as_ref()
                .zip(requirement)
                .is_some_and(|(peer, requirement)| peer.satisfies(requirement))
        {
            return Err(io::Error::other("Direct import receiver identity changed"));
        }
        tokio::time::timeout(Duration::from_secs(3), async {
            stream.write_u32(package.len() as u32).await?;
            if automatic {
                stream.write_all(package_code(&package).as_bytes()).await?;
            }
            stream.write_all(package.as_bytes()).await
        })
        .await??;
        *state
            .1
            .lock()
            .map_err(|_| io::Error::other("Direct import unavailable"))? = Some(Receipt {
            id: id.clone(),
            package,
            total,
            automatic,
            status: ImportStatus {
                outcomes: None,
                state: "waiting",
                saved: 0,
                needs_sign_in: 0,
                failed: 0,
            },
        });
        let _ = written.send(());
        let handle = app.clone();
        let status_id = id.clone();
        let task = tokio::spawn(async move {
            receive_status(handle, stream, status_id).await;
        });
        if let Ok(mut previous) = state.2.lock() {
            if let Some(previous) = previous.replace(task.abort_handle()) {
                previous.abort();
            }
        }
    }
    Ok(())
}

async fn receive_status(app: AppHandle, mut stream: UnixStream, id: String) {
    let receive = async {
        loop {
            let size = stream.read_u32().await?;
            if size == 0 || size > READ_LIMIT {
                return Err(io::Error::other("Invalid result"));
            }
            let mut bytes = vec![0; size as usize];
            stream.read_exact(&mut bytes).await?;
            let result: ReceiverResult =
                serde_json::from_slice(&bytes).map_err(io::Error::other)?;
            let state = app.state::<DirectImport>();
            let mut receipt = state
                .1
                .lock()
                .map_err(|_| io::Error::other("Status unavailable"))?;
            let receipt = receipt
                .as_mut()
                .filter(|receipt| receipt.id == id)
                .ok_or_else(|| io::Error::other("Transfer closed"))?;
            if receipt.automatic && result.outcomes.is_none() {
                return Err(io::Error::other("Missing import results"));
            }
            receipt.status = result.status(receipt.total)?;
            if receipt.status.failed == 0 {
                return Ok::<(), io::Error>(());
            }
        }
    };
    let result = tokio::time::timeout(REQUEST_TIMEOUT, receive).await;
    if !matches!(result, Ok(Ok(()))) {
        if let Ok(mut receipt) = app.state::<DirectImport>().1.lock() {
            if let Some(receipt) = receipt.as_mut().filter(|receipt| receipt.id == id) {
                if receipt.status.state == "waiting" {
                    receipt.status.state = "unavailable";
                }
            }
        }
    }
}

// A discovery probe never starts onboarding or transmits account data.
// Verification is repeated on the actual connection and again before delivery.
async fn connect_peer(
    directory: &Path,
    endpoint: &str,
    pin: Option<&str>,
) -> io::Result<UnixStream> {
    let socket = tokio::time::timeout(
        Duration::from_secs(2),
        UnixStream::connect(directory.join(endpoint)),
    )
    .await??;
    if socket.peer_cred()?.uid() != fs::metadata(directory)?.uid()
        || pin.is_some_and(|requirement| {
            !PeerToken::read(&socket).is_some_and(|peer| peer.satisfies(requirement))
        })
    {
        return Err(io::Error::from(io::ErrorKind::PermissionDenied));
    }
    Ok(socket)
}

async fn installed_receiver(app: &AppHandle) -> Option<PathBuf> {
    let requirement = automatic_requirement()?;
    let home = app.path().home_dir().ok()?;
    tauri::async_runtime::spawn_blocking(move || {
        [home.join("Applications"), PathBuf::from("/Applications")]
            .into_iter()
            .map(|dir| dir.join("Mailspring MailPort Preview.app"))
            .find(|app| {
                app.is_dir()
                    && Command::new("/usr/bin/codesign")
                        .args(["--verify", "--strict"])
                        .arg(format!("-R={requirement}"))
                        .arg(app)
                        .output()
                        .is_ok_and(|output| output.status.success())
            })
    })
    .await
    .ok()
    .flatten()
}

#[tauri::command]
pub async fn vault_discover_mailspring(
    window: WebviewWindow,
    app: AppHandle,
) -> Result<&'static str, String> {
    if window.label() != "main" || !vault::vault_session_active(app.state())? {
        return Ok("unavailable");
    }
    let directory = app.path().app_data_dir().map_err(|_| "Unavailable")?;
    if let Some(pin) = automatic_requirement() {
        match connect_peer(&directory, AUTO_ENDPOINT, Some(&pin)).await {
            Ok(_) => return Ok("verified"),
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied => return Ok("untrusted"),
            Err(_) => {}
        }
        if installed_receiver(&app).await.is_some() {
            return Ok("installed");
        }
    }
    Ok(
        match connect_peer(&directory, LINK_ENDPOINT, RECEIVER_REQUIREMENT).await {
            Ok(_) => "manual",
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied => "untrusted",
            Err(_) => "unavailable",
        },
    )
}

#[tauri::command]
pub async fn vault_open_mailspring(
    window: WebviewWindow,
    app: AppHandle,
    id: String,
) -> Result<(), String> {
    const CLOSED: &str = "Open the Mailspring preview to continue.";
    if window.label() != "main"
        || !vault::vault_session_active(app.state())?
        || !app
            .state::<DirectImport>()
            .1
            .lock()
            .map_err(|_| CLOSED)?
            .as_ref()
            .is_some_and(|receipt| receipt.id == id && receipt.automatic)
    {
        return Err(CLOSED.into());
    }
    let directory = app.path().app_data_dir().map_err(|_| CLOSED)?;
    let pin = automatic_requirement().ok_or(CLOSED)?;
    let mut socket = connect_peer(&directory, AUTO_ENDPOINT, Some(&pin))
        .await
        .map_err(|_| CLOSED)?;
    tokio::time::timeout(Duration::from_secs(3), async {
        socket.write_all(SHOW_REQUEST).await?;
        let mut reply = [0; LINK_REPLY.len()];
        socket.read_exact(&mut reply).await?;
        Ok::<_, io::Error>(reply)
    })
    .await
    .ok()
    .and_then(Result::ok)
    .filter(|reply| reply == LINK_REPLY)
    .map(|_| ())
    .ok_or_else(|| CLOSED.to_string())
}

fn receiver_starting(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused
    )
}

async fn wait_for_receiver<T, F: std::future::Future<Output = io::Result<T>>>(
    attempts: usize,
    delay: Duration,
    mut connect: impl FnMut() -> F,
) -> io::Result<Option<T>> {
    for _ in 0..attempts {
        tokio::time::sleep(delay).await;
        match connect().await {
            Ok(receiver) => return Ok(Some(receiver)),
            Err(error) if receiver_starting(&error) => {}
            Err(error) => return Err(error),
        }
    }
    Ok(None)
}

async fn automatic_socket(app: &AppHandle, directory: &Path) -> Result<Option<UnixStream>, String> {
    let Some(pin) = automatic_requirement() else {
        return Ok(None);
    };
    const UNTRUSTED: &str = "Could not verify the Mailspring preview. No accounts were sent.";
    match connect_peer(directory, AUTO_ENDPOINT, Some(&pin)).await {
        Ok(socket) => return Ok(Some(socket)),
        Err(error) if receiver_starting(&error) => {}
        Err(_) => return Err(UNTRUSTED.into()),
    }
    let Some(path) = installed_receiver(app).await else {
        return Ok(None);
    };
    let opened = tauri::async_runtime::spawn_blocking(move || {
        Command::new("/usr/bin/open")
            .arg("-g")
            .arg(path)
            .output()
            .is_ok_and(|output| output.status.success())
    })
    .await
    .unwrap_or(false);
    if opened {
        let socket = wait_for_receiver(50, Duration::from_millis(200), || {
            connect_peer(directory, AUTO_ENDPOINT, Some(&pin))
        })
        .await
        .map_err(|_| UNTRUSTED)?;
        if let Some(socket) = socket {
            return Ok(Some(socket));
        }
    }
    Err("Mailspring did not open. Start the preview and try again.".into())
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum LinkMode {
    Verified,
    Manual,
}

impl DirectImport {
    fn begin_link(&self) -> Result<tokio::sync::MutexGuard<'_, ()>, &'static str> {
        const BUSY: &str = "An import is already in progress. Finish or cancel it first.";
        let link = self.3.try_lock().map_err(|_| BUSY)?;
        if self.0.lock().map_err(|_| "Import unavailable.")?.is_some() {
            return Err(BUSY);
        }
        Ok(link)
    }
}

#[tauri::command]
pub(crate) async fn vault_link_mailspring(
    window: WebviewWindow,
    app: AppHandle,
    state: State<'_, DirectImport>,
    mode: LinkMode,
) -> Result<(), String> {
    const UNAVAILABLE: &str = "Open the Mailspring preview and try again.";
    if window.label() != "main" || !vault::vault_session_active(app.state())? {
        return Err("Unlock MailPort to link an email app.".into());
    }
    let _link = state.begin_link()?;
    let directory = app.path().app_data_dir().map_err(|_| UNAVAILABLE)?;
    if matches!(mode, LinkMode::Verified) {
        let mut socket = automatic_socket(&app, &directory)
            .await?
            .ok_or("The verified Mailspring preview is unavailable. Open it or choose another transfer option.")?;
        tokio::time::timeout(Duration::from_secs(3), socket.write_all(AUTO_REQUEST))
            .await
            .map_err(|_| UNAVAILABLE)?
            .map_err(|_| UNAVAILABLE)?;
        let (ready, waiting) = oneshot::channel();
        tauri::async_runtime::spawn(async move { handle(&app, socket, true, Some(ready)).await });
        return waiting.await.map_err(|_| {
            "The verified request did not open. Cancel any pending import and try again.".into()
        });
    }
    let handshake = async {
        let mut socket = connect_peer(&directory, LINK_ENDPOINT, RECEIVER_REQUIREMENT).await?;
        socket.write_all(LINK_REQUEST).await?;
        let mut reply = [0; LINK_REPLY.len()];
        socket.read_exact(&mut reply).await?;
        if reply != LINK_REPLY {
            return Err(io::Error::other("Invalid Mailspring link response"));
        }
        Ok::<_, io::Error>(())
    };
    tokio::time::timeout(Duration::from_secs(3), handshake)
        .await
        .map_err(|_| UNAVAILABLE)?
        .map_err(|_| UNAVAILABLE)?;

    // The invitation contains no account data. Wait for the receiver's
    // separate, expiring encrypted-transfer request before showing approval.
    tokio::time::timeout(Duration::from_secs(12), async {
        loop {
            if state
                .0
                .lock()
                .map_err(|_| UNAVAILABLE)?
                .as_ref()
                .is_some_and(|p| !p.automatic)
            {
                return Ok::<_, &str>(());
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await
    .map_err(|_| "Mailspring did not request an import. Try again.")??;
    Ok(())
}

#[tauri::command]
pub fn vault_direct_request(
    window: WebviewWindow,
    app: AppHandle,
    state: State<'_, DirectImport>,
) -> Option<DirectRequest> {
    if window.label() != "main" {
        return None;
    }
    let (id, receiver_verified, automatic) = {
        let pending = state.0.lock().ok()?;
        let pending = pending.as_ref()?;
        (
            pending.id.clone(),
            pending.receiver_verified,
            pending.automatic,
        )
    };
    Some(DirectRequest {
        id,
        accounts: vault::direct_account_summaries(&app),
        receiver_verified,
        automatic,
    })
}

#[tauri::command]
pub fn vault_direct_cancel(window: WebviewWindow, state: State<'_, DirectImport>, id: String) {
    if window.label() != "main" {
        return;
    }
    if let Ok(mut pending) = state.0.lock() {
        if pending.as_ref().is_some_and(|request| request.id == id) {
            *pending = None;
        }
    }
}

#[tauri::command]
pub async fn vault_direct_approve(
    window: WebviewWindow,
    app: AppHandle,
    id: String,
    ids: Vec<String>,
    verified_code: String,
) -> Result<String, String> {
    const CLOSED: &str = "The import request has closed. Start again in Mailspring.";
    if window.label() != "main" {
        return Err(CLOSED.into());
    }
    let state = app.state::<DirectImport>();
    let total = ids.len();
    let request = {
        let mut pending = state.0.lock().map_err(|_| CLOSED)?;
        let pending = pending
            .as_mut()
            .filter(|pending| pending.id == id)
            .ok_or(CLOSED)?;
        pending.take_verified_request(&verified_code)?
    };
    let package = vault::approve_direct_accounts(app.clone(), ids, request).await;
    let pending = {
        let mut pending = state.0.lock().map_err(|_| CLOSED)?;
        if !pending.as_ref().is_some_and(|request| request.id == id) {
            return Err(CLOSED.into());
        }
        pending.take().ok_or(CLOSED)?
    };
    let package = package?;
    let code = package_code(&package);
    let (written, delivery) = oneshot::channel();
    pending
        .reply
        .send(Delivery {
            package,
            total,
            written,
        })
        .map_err(|_| CLOSED)?;
    delivery.await.map_err(|_| CLOSED)?;
    Ok(code)
}

#[tauri::command]
pub fn vault_direct_import_status(
    window: WebviewWindow,
    state: State<'_, DirectImport>,
    id: String,
) -> Option<ImportStatus> {
    if window.label() != "main" {
        return None;
    }
    state
        .1
        .lock()
        .ok()?
        .as_ref()
        .filter(|receipt| receipt.id == id)
        .map(|receipt| receipt.status.clone())
}

#[tauri::command]
pub async fn vault_direct_save_package(
    window: WebviewWindow,
    app: AppHandle,
    id: String,
) -> Result<Option<vault::SavedTransfer>, String> {
    if window.label() != "main" {
        return Err("The transfer is unavailable.".into());
    }
    let package = app
        .state::<DirectImport>()
        .1
        .lock()
        .map_err(|_| "The transfer is unavailable.")?
        .as_ref()
        .filter(|receipt| receipt.id == id)
        .map(|receipt| receipt.package.clone())
        .ok_or("The transfer is unavailable. Start a new transfer.")?;
    vault::save_direct_package(app, package).await
}

#[tauri::command]
pub fn vault_direct_clear_receipt(
    window: WebviewWindow,
    state: State<'_, DirectImport>,
    id: String,
) {
    if window.label() != "main" {
        return;
    }
    if let Ok(mut receipt) = state.1.lock() {
        if receipt.as_ref().is_some_and(|receipt| receipt.id == id) {
            *receipt = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn result_status_distinguishes_saved_accounts_and_validates_counts() {
        let complete: ReceiverResult =
            serde_json::from_str(r#"{"saved":2,"needsSignIn":0,"failed":0}"#).unwrap();
        assert_eq!(complete.status(2).unwrap().state, "complete");
        let partial: ReceiverResult =
            serde_json::from_str(r#"{"saved":1,"needsSignIn":0,"failed":1}"#).unwrap();
        assert_eq!(partial.status(2).unwrap().state, "attention");
        let sign_in: ReceiverResult =
            serde_json::from_str(r#"{"saved":1,"needsSignIn":1,"failed":0}"#).unwrap();
        assert_eq!(sign_in.status(2).unwrap().state, "attention");
        let invalid: ReceiverResult =
            serde_json::from_str(r#"{"saved":3,"needsSignIn":0,"failed":0}"#).unwrap();
        assert!(invalid.status(2).is_err());
        assert!(serde_json::from_str::<ReceiverResult>(
            r#"{"saved":2,"needsSignIn":0,"failed":0,"extra":true}"#
        )
        .is_err());
    }

    #[test]
    fn ordered_results_must_match_the_totals() {
        let valid: ReceiverResult = serde_json::from_str(
            r#"{"saved":1,"needsSignIn":1,"failed":1,"outcomes":["failed","saved","needs-sign-in"]}"#
        ).unwrap();
        let status = valid.status(3).unwrap();
        assert_eq!(
            status.outcomes.unwrap(),
            [Outcome::Failed, Outcome::Saved, Outcome::NeedsSignIn]
        );
        for invalid in [
            r#"["failed","failed","saved"]"#,
            r#"["saved"]"#,
            r#"["connected","failed","needs-sign-in"]"#,
        ] {
            let frame = format!(r#"{{"saved":1,"failed":1,"needsSignIn":1,"outcomes":{invalid}}}"#);
            if let Ok(result) = serde_json::from_str::<ReceiverResult>(&frame) {
                assert!(result.status(3).is_err());
            }
        }
    }

    #[tokio::test]
    async fn startup_retries_until_the_receiver_is_ready() {
        let mut probes = 0;
        let receiver = wait_for_receiver(4, Duration::ZERO, || {
            probes += 1;
            std::future::ready(match probes {
                1 => Err(io::ErrorKind::NotFound.into()),
                2 => Err(io::ErrorKind::ConnectionRefused.into()),
                _ => Ok("ready"),
            })
        })
        .await
        .unwrap();
        assert_eq!(receiver, Some("ready"));
        assert_eq!(probes, 3);
    }

    #[tokio::test]
    async fn startup_exhaustion_allows_a_fresh_attempt() {
        let mut probes = 0;
        let missing = wait_for_receiver(2, Duration::ZERO, || {
            probes += 1;
            std::future::ready(Err::<(), _>(io::ErrorKind::NotFound.into()))
        })
        .await
        .unwrap();
        assert_eq!(missing, None);
        assert_eq!(probes, 2);
        let retry = wait_for_receiver(2, Duration::ZERO, || std::future::ready(Ok(()))).await;
        assert_eq!(retry.unwrap(), Some(()));
    }

    #[tokio::test]
    async fn startup_stops_on_peer_verification_failure() {
        let mut probes = 0;
        let result = wait_for_receiver(4, Duration::ZERO, || {
            probes += 1;
            std::future::ready(Err::<(), _>(io::ErrorKind::PermissionDenied.into()))
        })
        .await;
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(probes, 1);
    }

    #[test]
    fn linking_rejects_duplicate_clicks_and_pending_manual_requests() {
        let state = DirectImport::default();
        let first = state.begin_link().unwrap();
        assert!(state.begin_link().is_err());
        drop(first);

        *state.0.lock().unwrap() = Some(test_pending());
        assert!(state.begin_link().is_err());
        state.0.lock().unwrap().take();
        assert!(state.begin_link().is_ok());
    }

    #[test]
    fn verified_automatic_request_is_consumed_once() {
        let mut pending = test_pending();
        pending.automatic = true;
        pending.receiver_verified = true;
        assert!(pending.take_verified_request("").is_ok());
        assert!(pending.take_verified_request("").is_err());
    }

    fn test_pending() -> Pending {
        use std::time::{SystemTime, UNIX_EPOCH};
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let request = ImportRequest::parse(
            &serde_json::json!({
                "format": "mailport-import-request",
                "version": 1,
                "requestId": "AAAAAAAAAAAAAAAAAAAAAA==",
                "clientName": "Mailspring",
                "expiresAt": now + 60,
                "publicKey": "AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE="
            })
            .to_string(),
        )
        .unwrap();
        let (reply, _) = oneshot::channel();
        Pending {
            id: "test".into(),
            request: Some(request),
            receiver_verified: false,
            automatic: false,
            reply,
        }
    }

    #[test]
    fn a_wrong_code_leaves_the_request_pending_and_a_match_consumes_it() {
        let mut pending = test_pending();
        let code = pending.request.as_ref().unwrap().verification_code();
        assert!(pending.take_verified_request("").is_err());
        assert!(pending.take_verified_request(&format!("{code}0")).is_err());
        pending.receiver_verified = true;
        assert!(
            pending.take_verified_request("").is_err(),
            "manual links still require a code"
        );
        pending.automatic = true;
        pending.receiver_verified = false;
        assert!(
            pending.take_verified_request("").is_err(),
            "automatic links require peer verification"
        );
        pending.receiver_verified = true;
        assert!(pending.take_verified_request(&code).is_err());
        pending.automatic = false;
        assert!(pending
            .take_verified_request(&code.to_ascii_lowercase())
            .is_ok());
        assert!(pending.take_verified_request(&code).is_err());
    }
}
