use super::*;
use crate::update::{newer, State, VERSION};

pub enum Event {
    Status(State),
    Ready(PathBuf),
}

fn worker(tx: &mpsc::Sender<Event>, target: Option<&str>, en: bool) -> Option<()> {
    let exe = std::env::current_exe().ok()?;
    if target.is_some() && !exe.file_name()?.to_str()?.eq_ignore_ascii_case("pulse.exe") {
        return None;
    }
    let shell = PathBuf::from(std::env::var_os("SystemRoot")?)
        .join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
    let mut child=Command::new(shell)
        .creation_flags(0x08000000)
        .args(["-NoProfile","-NonInteractive","-Command",concat!(include_str!("../update.ps1"),"\n",include_str!("../update-run.ps1"))])
        .env("PULSE_CURRENT",VERSION)
        .env("PULSE_TARGET",target.unwrap_or(""))
        .env("PULSE_ROOT",exe.parent()?)
        .env("PULSE_PARENT",std::process::id().to_string())
        .env("PULSE_FAILURE",if en{"Update failed. Reopen Pulse. If needed, check the Pulse-backup folder beside the app."}else{"تعذّر إتمام التحديث. أعد فتح البرنامج وتحقق من مجلد النسخة الاحتياطية بجانبه عند الحاجة."})
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let mut reply = String::new();
    BufReader::new(child.stdout.take()?)
        .read_line(&mut reply)
        .ok()?;
    let reply = reply.trim();
    if target.is_some() {
        let id = reply.strip_prefix("READY:")?;
        if id.len() != 32 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let signal = exe
            .parent()?
            .join(format!(".pulse-stage-{id}"))
            .join("install.ready");
        tx.send(Event::Ready(signal)).ok()?;
        return Some(());
    }
    if !child.wait().ok()?.success() {
        return None;
    }
    let state = if newer(reply, VERSION)? {
        State::Available(reply.into())
    } else {
        State::Current
    };
    tx.send(Event::Status(state)).ok()
}

pub fn start(tx: &mpsc::Sender<Event>, target: Option<String>, en: bool) {
    let tx = tx.clone();
    thread::spawn(move || {
        if worker(&tx, target.as_deref(), en).is_none() {
            let _ = tx.send(Event::Status(if target.is_some() {
                State::Failed
            } else {
                State::Offline
            }));
        }
    });
}
