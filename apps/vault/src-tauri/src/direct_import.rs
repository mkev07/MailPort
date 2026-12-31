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
const CLIENT_ENDPOINT: &str = "connect-v1.sock";
const CLIENT_REQUEST: &[u8] = b"mailport-connect-v1\n";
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
    Unknown,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportStatus {
    state: &'static str,
    saved: usize,
    needs_sign_in: usize,
    failed: usize,
    unknown: usize,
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

impl ImportStatus {
    fn apply_receipt(&mut self, next: Self) -> io::Result<()> {
        if let (Some(previous), Some(incoming)) = (&self.outcomes, &next.outcomes) {
            if previous.iter().zip(incoming).any(|(before, after)| {
                matches!(before, Outcome::Saved | Outcome::NeedsSignIn) && before != after
            }) {
                return Err(io::Error::other(
                    "Previously confirmed import result changed",
                ));
            }
        }
        *self = next;
        Ok(())
    }
}

impl ReceiverResult {
    fn status(self, total: usize) -> io::Result<ImportStatus> {
        let unknown = self.outcomes.as_ref().map_or(0, |items| {
            items
                .iter()
                .filter(|&&item| item == Outcome::Unknown)
                .count()
        });
        if self
            .saved
            .checked_add(self.needs_sign_in)
            .and_then(|n| n.checked_add(self.failed))
            .and_then(|n| n.checked_add(unknown))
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
            state: if self.failed > 0 || self.needs_sign_in > 0 || unknown > 0 {
                "attention"
            } else {
                "complete"
            },
            saved: self.saved,
            needs_sign_in: self.needs_sign_in,
            failed: self.failed,
            unknown,
        })
    }
}

struct Pending {
    id: String,
    request: Option<ImportRequest>,
    receiver_verified: bool,
    automatic: bool,
    client_first: bool,
    reply: oneshot::Sender<TransferReply>,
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

enum TransferReply {
    Package(Delivery),
    Cancelled,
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
    client_first: bool,
}

pub fn start(app: &AppHandle) -> io::Result<()> {
    start_listener(app, ENDPOINT, false)?;
    if automatic_requirement().is_some() {
        start_listener(app, CLIENT_ENDPOINT, true)?;
    }
    Ok(())
}

fn start_listener(app: &AppHandle, endpoint: &str, client_first: bool) -> io::Result<()> {
    let dir = app.path().app_data_dir().map_err(io::Error::other)?;
    let uid = fs::metadata(&dir)?.uid();
    let path = dir.join(endpoint);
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
        let slot = std::sync::Arc::new(tokio::sync::Semaphore::new(1));
        while let Ok((stream, _)) = listener.accept().await {
            if !stream.peer_cred().is_ok_and(|peer| peer.uid() == uid) {
                continue;
            }
            if !client_first {
                let _ = handle(&app, stream, false, false, None).await;
                continue;
            }
            // Refuse competing requests immediately instead of queuing one
            // that could unexpectedly open a second review later.
            let Ok(permit) = slot.clone().try_acquire_owned() else {
                continue;
            };
            let app = app.clone();
            tokio::spawn(async move {
                let _permit = permit;
                let _ = handle(&app, stream, true, true, None).await;
            });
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

async fn read_client_request(stream: &mut UnixStream) -> io::Result<ImportRequest> {
    let mut command = [0; CLIENT_REQUEST.len()];
    stream.read_exact(&mut command).await?;
    if command != CLIENT_REQUEST {
        return Err(io::Error::other("Unsupported Connect version"));
    }
    read_request(stream).await
}

fn transfer_deadline(
    expires_at: u64,
    now: std::time::SystemTime,
) -> io::Result<tokio::time::Instant> {
    let remaining = std::time::UNIX_EPOCH
        .checked_add(Duration::from_secs(expires_at))
        .and_then(|expiry| expiry.duration_since(now).ok())
        .filter(|duration| !duration.is_zero())
        .ok_or_else(|| io::Error::other("The import request expired"))?;
    Ok(tokio::time::Instant::now() + remaining.min(REQUEST_TIMEOUT))
}

async fn handle(
    app: &AppHandle,
    mut stream: UnixStream,
    automatic: bool,
    client_first: bool,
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
    let peer = PeerToken::read(&stream);
    let receiver_verified = match (peer.as_ref(), requirement) {
        (Some(peer), Some(requirement)) => peer.satisfies(requirement),
        _ => false,
    };
    if requirement.is_some() && !receiver_verified {
        return Err(io::Error::other("Untrusted direct import receiver"));
    }

    let request =
        tokio::time::timeout(Duration::from_secs(if automatic { 12 } else { 3 }), async {
            if client_first {
                read_client_request(&mut stream).await
            } else {
                read_request(&mut stream).await
            }
        })
        .await??;
    if request.client_name != "Mailspring" {
        return Err(io::Error::other("Unsupported import client"));
    }

    let (generation, mut seen_unlocked) =
        vault::direct_session_state(app.state()).map_err(io::Error::other)?;
    let deadline = transfer_deadline(request.expires_at, std::time::SystemTime::now())?;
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
            client_first,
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
        result = tokio::time::timeout_at(deadline, response) => result.ok().and_then(|reply| reply.ok()),
        _ = async {
            loop {
                tokio::time::sleep(Duration::from_millis(200)).await;
                let Ok((current, unlocked)) = vault::direct_session_state(app.state()) else {
                    break;
                };
                if generation != current || (seen_unlocked && !unlocked) {
                    break;
                }
                seen_unlocked |= unlocked;
            }
        }, if automatic => None,
        _ = stream.read_u8() => None,
    };
    if let Ok(mut pending) = state.0.lock() {
        if pending.as_ref().is_some_and(|value| value.id == id) {
            *pending = None;
        }
    }
    if let Some(TransferReply::Cancelled) = &result {
        if client_first
            && peer
                .as_ref()
                .zip(requirement)
                .is_some_and(|(peer, pin)| peer.satisfies(pin))
        {
            // Connect v1 reserves a zero-length package frame for cancellation.
            tokio::time::timeout(Duration::from_secs(3), stream.write_u32(0)).await??;
        }
        return Ok(());
    }
    if let Some(TransferReply::Package(Delivery {
        package,
        total,
        written,
    })) = result
    {
        if receiver_verified
            && !peer
                .as_ref()
                .zip(requirement)
                .is_some_and(|(peer, requirement)| peer.satisfies(requirement))
        {
            return Err(io::Error::other("Direct import receiver identity changed"));
        }
        if vault::direct_session_state(app.state()).map_err(io::Error::other)? != (generation, true)
        {
            return Err(io::Error::other("Vault locked before transfer"));
        }
        if tokio::time::Instant::now() >= deadline {
            return Err(io::Error::other(
                "The import request expired before sending",
            ));
        }
        let delivered = matches!(
            tokio::time::timeout(Duration::from_secs(3), async {
                stream.write_u32(package.len() as u32).await?;
                if automatic {
                    stream.write_all(package_code(&package).as_bytes()).await?;
                }
                stream.write_all(package.as_bytes()).await
            })
            .await,
            Ok(Ok(()))
        );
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
                state: if delivered { "waiting" } else { "unavailable" },
                saved: 0,
                needs_sign_in: 0,
                failed: 0,
                unknown: 0,
            },
        });
        let history_id = uuid::Uuid::new_v4().to_string();
        let _ = vault::record_direct_history(
            app,
            generation,
            history_id.clone(),
            total,
            receiver_verified,
            None,
        );
        let _ = written.send(());
        if !delivered {
            return Ok(());
        }
        let handle = app.clone();
        let status_id = id.clone();
        let task = tokio::spawn(async move {
            receive_status(
                stream,
                &status_id,
                &handle.state::<DirectImport>().1,
                REQUEST_TIMEOUT,
            )
            .await;
            let status = handle
                .state::<DirectImport>()
                .1
                .lock()
                .ok()
                .and_then(|receipt| {
                    receipt
                        .as_ref()
                        .filter(|r| {
                            r.id == status_id
                                && r.status.state != "waiting"
                                && r.status.state != "unavailable"
                        })
                        .map(|r| (r.status.state.to_owned(), r.status.saved))
                });
            if let Some(status) = status {
                let _ = vault::record_direct_history(
                    &handle,
                    generation,
                    history_id,
                    total,
                    receiver_verified,
                    Some(status),
                );
            }
        });
        if let Ok(mut previous) = state.2.lock() {
            if let Some(previous) = previous.replace(task.abort_handle()) {
                previous.abort();
            }
        }
    }
    Ok(())
}

async fn receive_status(
    mut stream: UnixStream,
    id: &str,
    receipts: &Mutex<Option<Receipt>>,
    timeout: Duration,
) {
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
            let mut receipt = receipts
                .lock()
                .map_err(|_| io::Error::other("Status unavailable"))?;
            let receipt = receipt
                .as_mut()
                .filter(|receipt| receipt.id == id)
                .ok_or_else(|| io::Error::other("Transfer closed"))?;
            if receipt.automatic && result.outcomes.is_none() {
                return Err(io::Error::other("Missing import results"));
            }
            receipt
                .status
                .apply_receipt(result.status(receipt.total)?)?;
            if receipt.status.failed == 0 {
                return Ok::<(), io::Error>(());
            }
        }
    };
    let result = tokio::time::timeout(timeout, receive).await;
    if !matches!(result, Ok(Ok(()))) {
        if let Ok(mut receipt) = receipts.lock() {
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
    id: Option<String>,
) -> Result<(), String> {
    const CLOSED: &str = "Open the Mailspring preview to continue.";
    if window.label() != "main" || !vault::vault_session_active(app.state())? {
        return Err(CLOSED.into());
    }
    if let Some(id) = id {
        if !app
            .state::<DirectImport>()
            .1
            .lock()
            .map_err(|_| CLOSED)?
            .as_ref()
            .is_some_and(|receipt| receipt.id == id && receipt.automatic)
        {
            return Err(CLOSED.into());
        }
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
        tauri::async_runtime::spawn(
            async move { handle(&app, socket, true, false, Some(ready)).await },
        );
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
    let (id, receiver_verified, automatic, client_first) = {
        let pending = state.0.lock().ok()?;
        let pending = pending.as_ref()?;
        (
            pending.id.clone(),
            pending.receiver_verified,
            pending.automatic,
            pending.client_first,
        )
    };
    Some(DirectRequest {
        id,
        accounts: vault::direct_account_summaries(&app),
        receiver_verified,
        automatic,
        client_first,
    })
}

#[tauri::command]
pub fn vault_direct_cancel(window: WebviewWindow, state: State<'_, DirectImport>, id: String) {
    if window.label() != "main" {
        return;
    }
    if let Ok(mut pending) = state.0.lock() {
        if pending.as_ref().is_some_and(|request| request.id == id) {
            if let Some(request) = pending.take() {
                let _ = request.reply.send(TransferReply::Cancelled);
            }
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
    let package = match package {
        Ok(package) => package,
        Err(error) => {
            if error == crate::quick_unlock::TRANSFER_CANCELLED {
                let _ = pending.reply.send(TransferReply::Cancelled);
            }
            return Err(error);
        }
    };
    let code = package_code(&package);
    let (written, delivery) = oneshot::channel();
    pending
        .reply
        .send(TransferReply::Package(Delivery {
            package,
            total,
            written,
        }))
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
    fn mixed_receipt_retains_confirmed_and_unknown_results() {
        let frame = r#"{"saved":1,"needsSignIn":1,"failed":0,"outcomes":["saved","unknown","needs-sign-in"]}"#;
        let result: ReceiverResult = serde_json::from_str(frame).unwrap();
        let status = result.status(3).unwrap();
        assert_eq!(status.state, "attention");
        assert_eq!(
            (
                status.saved,
                status.needs_sign_in,
                status.failed,
                status.unknown
            ),
            (1, 1, 0, 1)
        );
        assert_eq!(
            status.outcomes.unwrap(),
            [Outcome::Saved, Outcome::Unknown, Outcome::NeedsSignIn]
        );
        let mismatched = frame.replace(r#""failed":0"#, r#""failed":1"#);
        let invalid: ReceiverResult = serde_json::from_str(&mismatched).unwrap();
        assert!(invalid.status(3).is_err());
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

    fn waiting_receipt() -> Mutex<Option<Receipt>> {
        Mutex::new(Some(Receipt {
            id: "synthetic-attempt".into(),
            package: String::new(),
            total: 1,
            automatic: true,
            status: ImportStatus {
                state: "waiting",
                saved: 0,
                needs_sign_in: 0,
                failed: 0,
                unknown: 0,
                outcomes: None,
            },
        }))
    }

    #[tokio::test]
    async fn disconnect_missing_or_invalid_receipt_leaves_delivery_unknown() {
        for input in [None, Some(b"".as_slice()), Some(b"invalid".as_slice())] {
            let (mut client, vault) = UnixStream::pair().unwrap();
            let receipt = waiting_receipt();
            if let Some(payload) = input {
                if !payload.is_empty() {
                    client.write_u32(payload.len() as u32).await.unwrap();
                    client.write_all(payload).await.unwrap();
                }
            } else {
                drop(client);
            }
            receive_status(
                vault,
                "synthetic-attempt",
                &receipt,
                Duration::from_millis(20),
            )
            .await;
            let stored = receipt.into_inner().unwrap().unwrap().status;
            assert_eq!(stored.state, "unavailable");
            assert_eq!(stored.saved, 0);
            assert!(stored.outcomes.is_none());
        }
    }

    #[tokio::test]
    async fn valid_final_receipt_stops_reading_later_results() {
        let (mut client, vault) = UnixStream::pair().unwrap();
        let receipt = waiting_receipt();
        for body in [
            br#"{"saved":1,"needsSignIn":0,"failed":0,"outcomes":["saved"]}"#.as_slice(),
            br#"{"saved":0,"needsSignIn":0,"failed":1,"outcomes":["failed"]}"#.as_slice(),
        ] {
            client.write_u32(body.len() as u32).await.unwrap();
            client.write_all(body).await.unwrap();
        }
        receive_status(
            vault,
            "synthetic-attempt",
            &receipt,
            Duration::from_millis(100),
        )
        .await;
        let stored = receipt.into_inner().unwrap().unwrap().status;
        assert_eq!(stored.state, "complete");
        assert_eq!(stored.outcomes.unwrap(), [Outcome::Saved]);
    }

    #[test]
    fn transfer_deadline_rejects_expiry_and_caps_the_review_window() {
        let now = std::time::UNIX_EPOCH + Duration::from_secs(100);
        assert!(transfer_deadline(99, now).is_err());
        assert!(transfer_deadline(100, now).is_err());
        let start = tokio::time::Instant::now();
        let short = transfer_deadline(101, now).unwrap();
        let capped = transfer_deadline(1100, now).unwrap();
        assert!(short >= start + Duration::from_secs(1));
        assert!(short <= tokio::time::Instant::now() + Duration::from_secs(1));
        assert!(capped >= start + REQUEST_TIMEOUT);
        assert!(capped <= tokio::time::Instant::now() + REQUEST_TIMEOUT);
    }

    #[test]
    fn retry_receipts_preserve_confirmed_outcomes() {
        let status = |outcomes: Vec<Outcome>| {
            ReceiverResult {
                saved: outcomes
                    .iter()
                    .filter(|&&item| item == Outcome::Saved)
                    .count(),
                needs_sign_in: outcomes
                    .iter()
                    .filter(|&&item| item == Outcome::NeedsSignIn)
                    .count(),
                failed: outcomes
                    .iter()
                    .filter(|&&item| item == Outcome::Failed)
                    .count(),
                outcomes: Some(outcomes),
            }
            .status(3)
            .unwrap()
        };
        for unresolved in [Outcome::Failed, Outcome::Unknown] {
            let original = vec![Outcome::Saved, Outcome::NeedsSignIn, unresolved];
            let mut current = status(original.clone());
            assert!(current
                .apply_receipt(status(vec![
                    Outcome::Unknown,
                    Outcome::NeedsSignIn,
                    Outcome::Saved,
                ]))
                .is_err());
            assert_eq!(current.outcomes.as_ref().unwrap(), &original);
            current
                .apply_receipt(status(vec![
                    Outcome::Saved,
                    Outcome::NeedsSignIn,
                    Outcome::Saved,
                ]))
                .unwrap();
            assert_eq!(current.saved, 2);
            assert_eq!(current.unknown, 0);
        }
    }

    #[tokio::test]
    async fn client_first_rejects_an_unsupported_version_before_reading_the_request() {
        let (mut client, mut vault) = UnixStream::pair().unwrap();
        client.write_all(b"mailport-connect-v2\n").await.unwrap();
        let error =
            tokio::time::timeout(Duration::from_millis(100), read_client_request(&mut vault))
                .await
                .expect("reject version without waiting for a request frame")
                .err()
                .expect("unsupported version");
        assert_eq!(error.to_string(), "Unsupported Connect version");
    }

    #[tokio::test]
    async fn client_first_reads_a_versioned_request() {
        let (mut client, mut vault) = UnixStream::pair().unwrap();
        let request = test_pending().request.unwrap();
        let body = test_request_body();
        client.write_all(CLIENT_REQUEST).await.unwrap();
        client.write_u32(body.len() as u32).await.unwrap();
        client.write_all(body.as_bytes()).await.unwrap();
        let actual = read_client_request(&mut vault).await.unwrap();
        assert_eq!(actual.verification_code(), request.verification_code());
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

    fn test_request_body() -> String {
        use std::time::{SystemTime, UNIX_EPOCH};
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        serde_json::json!({
            "format": "mailport-import-request",
            "version": 1,
            "requestId": "AAAAAAAAAAAAAAAAAAAAAA==",
            "clientName": "Mailspring",
            "expiresAt": now + 60,
            "publicKey": "AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE="
        })
        .to_string()
    }

    fn test_pending() -> Pending {
        let request = ImportRequest::parse(&test_request_body()).unwrap();
        let (reply, _) = oneshot::channel();
        Pending {
            id: "test".into(),
            request: Some(request),
            receiver_verified: false,
            automatic: false,
            client_first: false,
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
