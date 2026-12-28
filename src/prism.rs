//! "Download with Prism": hands a download to the Prism download manager, if the person has it.
//!
//! Prism registers a small helper for browser add-ons (native messaging): a program that reads
//! `length (u32) + JSON` and answers the same way. It gets the address, the page and a file name.
//! It never gets cookies, and nothing from a private window.

use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use serde_json::{Value, json};

use crate::platform;

const HOST_NAME: &str = "dev.prism.host";
/// What Prism's own add-on for Firefox is called. The helper gets it as an argument.
const ADD_ON: &str = "prism@prismdl.site";
const ANSWER_LIMIT: u32 = 1024 * 1024;
/// Prism may have to start first.
const LIMIT_WITH_START: Duration = Duration::from_secs(12);
const LIMIT: Duration = Duration::from_secs(4);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Host {
    manifest: PathBuf,
    program: PathBuf,
}

/// The helper, when Prism is installed.
pub fn find() -> Option<Host> {
    let registered = platform::native_messaging_manifest(HOST_NAME);
    // Tests in a debug build use a stand-in, so that nothing lands in the person's own list.
    #[cfg(debug_assertions)]
    let registered = std::env::var_os("MB_PRISM_HOST").map(PathBuf::from).or(registered);
    let manifest = registered?;
    let program = program_of(&std::fs::read_to_string(&manifest).ok()?)?;
    program.is_file().then_some(Host { manifest, program })
}

fn program_of(manifest: &str) -> Option<PathBuf> {
    let json: Value = serde_json::from_str(manifest).ok()?;
    let is = |key: &str, value: &str| json.get(key).and_then(Value::as_str) == Some(value);
    let path = PathBuf::from(json.get("path")?.as_str()?);
    (is("name", HOST_NAME) && is("type", "stdio") && path.is_absolute()).then_some(path)
}

/// What Prism is told about a file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Job {
    pub url: String,
    /// The page that the file comes from.
    pub page: Option<String>,
    pub file_name: Option<String>,
    pub size: Option<u64>,
    pub user_agent: String,
    /// The person chose it in a menu. Otherwise Prism is not started for it.
    pub chosen: bool,
}

const REQUEST_ID: &str = "download-1";

fn message(job: &Job) -> Value {
    let mut out = json!({
        "id": REQUEST_ID,
        "type": "download",
        "url": job.url,
        "method": "GET",
        "cookies": "",
        "userAgent": job.user_agent,
        "incognito": false,
        "source": if job.chosen { "contextMenu" } else { "capture" },
    });
    if let Some(page) = &job.page {
        out["referrer"] = json!(page);
        out["pageUrl"] = json!(page);
    }
    if let Some(name) = job.file_name.as_deref().filter(|n| !n.is_empty()) {
        out["filename"] = json!(name);
    }
    if let Some(size) = job.size.filter(|s| *s > 0) {
        out["fileSize"] = json!(size);
    }
    if !job.chosen {
        out["noLaunch"] = json!(true);
    }
    out
}

fn write_message(to: &mut impl Write, message: &Value) -> std::io::Result<()> {
    let bytes = message.to_string().into_bytes();
    let length = u32::try_from(bytes.len()).map_err(std::io::Error::other)?;
    to.write_all(&length.to_ne_bytes())?;
    to.write_all(&bytes)?;
    to.flush()
}

fn read_message(from: &mut impl Read) -> std::io::Result<Value> {
    let mut length = [0u8; 4];
    from.read_exact(&mut length)?;
    let length = u32::from_ne_bytes(length);
    if length > ANSWER_LIMIT {
        return Err(std::io::Error::other("the answer is too long"));
    }
    let mut bytes = vec![0u8; length as usize];
    from.read_exact(&mut bytes)?;
    serde_json::from_slice(&bytes).map_err(std::io::Error::other)
}

/// The answer to our request says whether Prism took the file.
fn accepted(answer: &Value) -> Option<bool> {
    (answer.get("id").and_then(Value::as_str) == Some(REQUEST_ID))
        .then(|| answer.get("accepted").and_then(Value::as_bool) == Some(true))
}

/// Hand over a download and wait for the answer. Takes up to [`LIMIT_WITH_START`]: never on the
/// thread of the windows.
pub fn send(host: &Host, job: &Job) -> Result<(), String> {
    let mut command = Command::new(&host.program);
    command.arg(&host.manifest).arg(ADD_ON);
    command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    let mut child = platform::update::quiet(&mut command).spawn().map_err(|e| format!("the helper did not start: {e}"))?;
    let (Some(mut input), Some(mut output)) = (child.stdin.take(), child.stdout.take()) else {
        return Err("the helper has no pipes".into());
    };
    let (tell, told) = mpsc::channel();
    let reader = std::thread::Builder::new().name("prism-answer".into()).spawn(move || {
        let answer = loop {
            match read_message(&mut output) {
                Ok(value) => match accepted(&value) {
                    Some(true) => break Ok(()),
                    Some(false) => break Err(format!("refused: {}", value.get("error").unwrap_or(&Value::Null))),
                    None => {}
                },
                Err(e) => break Err(format!("no answer: {e}")),
            }
        };
        let _ = tell.send(answer);
    });
    let wait = if job.chosen { LIMIT_WITH_START } else { LIMIT };
    let result = match (reader, write_message(&mut input, &message(job))) {
        (Ok(_), Ok(())) => told.recv_timeout(wait).unwrap_or_else(|_| Err("no answer in time".into())),
        (Err(e), _) | (_, Err(e)) => Err(e.to_string()),
    };
    // The helper ends when its input closes. One that doesn't is ended.
    drop(input);
    for _ in 0..20 {
        if !matches!(child.try_wait(), Ok(None)) {
            return result;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let _ = child.kill();
    let _ = child.wait();
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_manifest_of_prism_names_a_program() {
        let path = if cfg!(windows) { r"C:\\Prism\\prism-native-host.exe" } else { "/opt/prism/host" };
        let good = format!(r#"{{"name":"dev.prism.host","type":"stdio","path":"{path}"}}"#);
        assert!(program_of(&good).is_some());
        for bad in [
            good.replace("dev.prism", "dev.other"),
            good.replace("stdio", "other"),
            good.replace(path, "host.exe"),
            good.replace("path", "file"),
            "[]".to_string(),
            String::new(),
        ] {
            assert_eq!(program_of(&bad), None, "{bad}");
        }
    }

    #[test]
    fn a_job_never_carries_cookies_and_only_a_choice_starts_prism() {
        let job = Job { url: "https://a.b/f.zip".into(), page: Some("https://a.b/".into()), chosen: true, ..Job::default() };
        let chosen = message(&job);
        assert_eq!(chosen["cookies"], "");
        assert_eq!((&chosen["referrer"], &chosen["source"]), (&json!("https://a.b/"), &json!("contextMenu")));
        assert!(chosen.get("noLaunch").is_none() && chosen.get("filename").is_none());
        let automatic = message(&Job { chosen: false, size: Some(9), file_name: Some("f.zip".into()), ..job });
        assert_eq!((&automatic["noLaunch"], &automatic["fileSize"], &automatic["filename"]), (&json!(true), &json!(9), &json!("f.zip")));
    }

    #[test]
    fn messages_round_trip_and_long_ones_are_refused() {
        let mut pipe = Vec::new();
        write_message(&mut pipe, &json!({ "id": "x", "text": "ü" })).unwrap();
        assert_eq!(read_message(&mut pipe.as_slice()).unwrap()["text"], "ü");
        assert!(read_message(&mut [0xffu8, 0xff, 0xff, 0x7f, 1].as_slice()).is_err());
        assert!(read_message(&mut [5u8, 0, 0].as_slice()).is_err());
        assert_eq!(accepted(&json!({ "id": "other", "accepted": true })), None);
        assert_eq!(accepted(&json!({ "id": REQUEST_ID, "accepted": true })), Some(true));
        assert_eq!(accepted(&json!({ "id": REQUEST_ID, "error": "x" })), Some(false));
    }
}
