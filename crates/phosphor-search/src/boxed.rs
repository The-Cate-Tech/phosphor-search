// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! The box (D10, D11). The engine never runs outside it.
//!
//! Inside, the whole disk is read-only or not there at all. Home, /tmp, /var/tmp and /run
//! are empty memory filesystems that vanish with the last process. So "nothing is kept"
//! doesn't rest on the engine's promise not to write: the kernel refuses the write.
//!
//! What gets in: /usr and /etc read-only, the desktop's Wayland socket, and with sound on
//! the PulseAudio socket. What doesn't: the real home folder, other drives, the session
//! bus, SSH and GPG agents, the keyring, printers.
//!
//! Memory is kept off the disk too: no swap for the box where systemd allows it, and no
//! core dumps.

use crate::wire::{Msg, Setup, Swap};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

pub const BWRAP: &str = "/usr/bin/bwrap";
pub const SYSTEMD_RUN: &str = "/usr/bin/systemd-run";
/// Set inside the box. The engine also checks the box itself, so setting this by hand opens nothing.
pub const MARK: &str = "PHOSPHOR_SEARCH_BOX";

const CPU: &str = "/sys/devices/system/cpu";

/// Filesystems that live in memory, or are the kernel talking. Anything writable must be one of these.
const MEMORY_FS: [&str; 5] = ["tmpfs", "devtmpfs", "devpts", "proc", "mqueue"];

/// What the launcher knows about the PC, gathered once.
#[derive(Clone, Debug, Default)]
pub struct Host {
    pub uid: u32,
    pub home: String,
    /// The real `XDG_RUNTIME_DIR`.
    pub runtime: String,
    /// The desktop's Wayland socket: (real path, name inside the box).
    pub wayland: Option<(String, String)>,
    /// `/bin`, `/lib` and friends: links into /usr (to, from) on today's systems, real folders on old ones.
    pub links: Vec<(String, String)>,
    pub folders: Vec<String>,
    /// Where /etc/resolv.conf really is, when that is under /run.
    pub resolv: Option<String>,
    pub pulse: Option<String>,
    pub fontcache: bool,
    pub machine_id: bool,
    /// /sys/devices/system/cpu exists (the C library counts processors there).
    pub cpu: bool,
    /// Language, time zone, cursor: the few variables that pass.
    pub env: Vec<(String, String)>,
}

fn passes(key: &str) -> bool {
    matches!(key, "LANG" | "LANGUAGE" | "TZ" | "XDG_CURRENT_DESKTOP" | "XCURSOR_THEME" | "XCURSOR_SIZE") || key.starts_with("LC_")
}

impl Host {
    pub fn read() -> Host {
        let uid = unsafe { libc::geteuid() };
        let var = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
        let runtime = var("XDG_RUNTIME_DIR").unwrap_or_else(|| format!("/run/user/{uid}"));
        let wayland = var("WAYLAND_DISPLAY").and_then(|w| {
            let path = if w.starts_with('/') { PathBuf::from(&w) } else { Path::new(&runtime).join(&w) };
            let name = path.file_name()?.to_str()?.to_string();
            path.exists().then(|| (path.to_string_lossy().into_owned(), name))
        });
        let (mut links, mut folders) = (Vec::new(), Vec::new());
        for d in ["/bin", "/sbin", "/lib", "/lib64"] {
            match std::fs::read_link(d) {
                Ok(to) => links.push((to.to_string_lossy().into_owned(), d.to_string())),
                Err(_) if Path::new(d).is_dir() => folders.push(d.to_string()),
                Err(_) => {}
            }
        }
        let resolv = std::fs::canonicalize("/etc/resolv.conf").ok().map(|p| p.to_string_lossy().into_owned()).filter(|p| p.starts_with("/run/"));
        let pulse = Some(format!("{runtime}/pulse/native")).filter(|p| Path::new(p).exists());
        Host {
            uid,
            home: var("HOME").unwrap_or_default(),
            runtime,
            wayland,
            links,
            folders,
            resolv,
            pulse,
            fontcache: Path::new("/var/cache/fontconfig").is_dir(),
            machine_id: Path::new("/etc/machine-id").is_file(),
            cpu: Path::new(CPU).is_dir(),
            env: std::env::vars().filter(|(k, v)| passes(k) && !v.is_empty() && !v.contains('\0')).collect(),
        }
    }
}

/// What one start of the box needs.
#[derive(Clone, Debug, Default)]
pub struct Opts {
    pub program: String,
    pub args: Vec<String>,
    /// The engine needs the desktop. The self-test doesn't.
    pub display: bool,
    pub sound: bool,
}

fn inside(path: &str, dir: &str) -> bool {
    path == dir || path.starts_with(&format!("{}/", dir.trim_end_matches('/')))
}

/// The bubblewrap command line for a box. Order matters: later mounts sit on earlier ones,
/// and nothing can be mounted after the root is made read-only.
pub fn plan(h: &Host, o: &Opts) -> Result<Vec<String>, String> {
    if !h.home.starts_with('/')
        || h.home == "/"
        || ["/usr", "/etc", "/run", "/tmp", "/var/tmp", "/proc", "/dev", "/sys"].iter().any(|d| inside(&h.home, d))
    {
        return Err(format!("Your home folder is {:?}, and Phosphor Search can't put an empty one over that.", h.home));
    }
    let run = format!("/run/user/{}", h.uid);
    let mut a: Vec<String> = Vec::new();
    let mut add = |xs: &[&str]| a.extend(xs.iter().map(|x| x.to_string()));
    add(&[BWRAP, "--unshare-pid", "--unshare-ipc", "--unshare-uts", "--hostname", "phosphor-search", "--die-with-parent", "--new-session"]);
    add(&["--ro-bind", "/usr", "/usr"]);
    for (to, from) in &h.links {
        add(&["--symlink", to, from]);
    }
    for d in &h.folders {
        add(&["--ro-bind", d, d]);
    }
    add(&["--ro-bind", "/etc", "/etc", "--proc", "/proc", "--dev", "/dev"]);
    // Of /sys only the processor count. The rest describes this PC's hardware, and nothing in
    // here needs it. The engine's own sandbox insists that these folders exist; they are empty.
    for d in ["/sys/block", "/sys/bus", "/sys/class", "/sys/dev", "/sys/devices"] {
        add(&["--dir", d]);
    }
    if h.cpu {
        add(&["--ro-bind", CPU, CPU]);
    }
    if h.machine_id {
        // Nothing in here has any use for the number that names this PC.
        add(&["--ro-bind", "/dev/null", "/etc/machine-id"]);
    }
    add(&["--tmpfs", "/tmp", "--tmpfs", "/var/tmp", "--tmpfs", "/run", "--perms", "0700", "--dir", &run]);
    if o.display {
        let (path, name) = h.wayland.as_ref().ok_or("Phosphor Search needs a Wayland desktop session, and didn't find one.")?;
        add(&["--ro-bind", path, &format!("{run}/{name}")]);
    }
    if o.sound {
        if let Some(p) = &h.pulse {
            add(&["--ro-bind", p, &format!("{run}/pulse/native")]);
        }
    }
    if let Some(r) = &h.resolv {
        add(&["--ro-bind", r, r]);
    }
    if h.fontcache {
        add(&["--ro-bind", "/var/cache/fontconfig", "/var/cache/fontconfig"]);
    }
    add(&["--perms", "0700", "--tmpfs", &h.home, "--chdir", &h.home]);
    // A build that isn't installed under /usr (a developer's, or rpmbuild's): let it be seen, read-only.
    if let Some(dir) = Path::new(&o.program).parent().and_then(Path::to_str) {
        if !inside(dir, "/usr") {
            add(&["--ro-bind", dir, dir]);
        }
    }
    add(&["--remount-ro", "/", "--clearenv"]);
    let mut env: Vec<(String, String)> = h.env.clone();
    let fixed = [
        ("PATH", "/usr/bin:/usr/sbin"),
        ("HOME", h.home.as_str()),
        ("XDG_RUNTIME_DIR", run.as_str()),
        ("XDG_SESSION_TYPE", "wayland"),
        ("GDK_BACKEND", "wayland"),
        // No graphics card in 0.1 (D19): nothing to fingerprint, no shader cache, no driver in the way.
        ("GSK_RENDERER", "cairo"),
        ("GDK_DISABLE", "gl,vulkan,dmabuf"),
        ("WEBKIT_DISABLE_DMABUF_RENDERER", "1"),
        ("MESA_SHADER_CACHE_DISABLE", "true"),
        // There is no session bus in the box, so nothing should go looking for one.
        ("GSETTINGS_BACKEND", "memory"),
        ("GIO_USE_VFS", "local"),
        ("GTK_A11Y", "none"),
        ("NO_AT_BRIDGE", "1"),
        (MARK, "1"),
    ];
    env.extend(fixed.iter().map(|(k, v)| (k.to_string(), v.to_string())));
    if o.display {
        if let Some((_, name)) = &h.wayland {
            env.push(("WAYLAND_DISPLAY".into(), name.clone()));
        }
    }
    if o.sound && h.pulse.is_some() {
        env.push(("PULSE_SERVER".into(), format!("unix:{run}/pulse/native")));
    }
    for (k, v) in env {
        a.extend(["--setenv".to_string(), k, v]);
    }
    a.push("--".into());
    a.push(o.program.clone());
    a.extend(o.args.iter().cloned());
    Ok(a)
}

/// Does swap on this PC reach a disk? Compressed memory (zram) doesn't.
pub fn disk_swap(proc_swaps: &str) -> bool {
    proc_swaps.lines().skip(1).filter_map(|l| l.split_whitespace().next()).any(|dev| !dev.starts_with("/dev/zram"))
}

/// Whether the box can be kept out of swap, found by trying it.
pub fn swap_state() -> Swap {
    let on_disk = std::fs::read_to_string("/proc/swaps").map(|t| disk_swap(&t)).unwrap_or(true);
    let tried = Command::new(SYSTEMD_RUN)
        .args(["--user", "--scope", "--quiet", "--collect", "-p", "MemorySwapMax=0", "--", "/usr/bin/true"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output();
    match tried {
        Ok(o) if o.status.success() => Swap::Blocked,
        _ if !on_disk => Swap::None,
        Ok(o) => {
            let said = String::from_utf8_lossy(&o.stderr);
            let why = if said.contains("bus") || said.contains("connect") {
                "there is no systemd user session here"
            } else {
                "systemd wouldn't set a swap limit for it"
            };
            Swap::Open { why: why.into() }
        }
        Err(_) => Swap::Open { why: "systemd-run isn't installed".into() },
    }
}

/// The same command, in a place where the kernel may not swap it out.
pub fn no_swap(mut argv: Vec<String>) -> Vec<String> {
    let mut a: Vec<String> =
        [SYSTEMD_RUN, "--user", "--scope", "--quiet", "--collect", "-p", "MemorySwapMax=0", "--"].iter().map(|x| x.to_string()).collect();
    a.append(&mut argv);
    a
}

fn beside(name: &str) -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?.canonicalize().ok()?;
    let dir = exe.parent()?;
    [dir.join(name), dir.join("../libexec").join(name)].into_iter().find(|p| p.is_file()).and_then(|p| p.canonicalize().ok())
}

/// The engine. /usr/libexec when installed; next to this program in a build folder.
pub fn window_program() -> Option<PathBuf> {
    beside("phosphor-search-window")
}

pub fn notice_program() -> Option<PathBuf> {
    beside("phosphor-search-notice")
}

/// What stands in the way of opening the browser.
#[derive(Debug, PartialEq)]
pub enum Missing {
    Root,
    Bubblewrap,
    /// The engine program is there but a library it needs isn't: its name.
    Library(String),
    Window,
    Desktop,
}

/// Asks the engine program for its version, outside the box. That loads its libraries and
/// nothing else, so a missing one shows up here, by name, instead of as a silent failure.
pub fn engine_missing(program: &Path) -> Option<Missing> {
    match Command::new(program).arg("--version").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped()).output() {
        Ok(o) if o.status.success() => None,
        Ok(o) => {
            let said = String::from_utf8_lossy(&o.stderr);
            let lib = said.split("loading shared libraries: ").nth(1).and_then(|r| r.split(':').next()).unwrap_or("").trim().to_string();
            Some(Missing::Library(lib))
        }
        Err(_) => Some(Missing::Window),
    }
}

pub fn preflight(need_display: bool) -> Result<PathBuf, Missing> {
    if unsafe { libc::geteuid() } == 0 {
        return Err(Missing::Root);
    }
    if !Path::new(BWRAP).is_file() {
        return Err(Missing::Bubblewrap);
    }
    let program = window_program().ok_or(Missing::Window)?;
    if let Some(m) = engine_missing(&program) {
        return Err(m);
    }
    if need_display && Host::read().wayland.is_none() {
        return Err(Missing::Desktop);
    }
    Ok(program)
}

/// What the box looks like from inside it.
#[derive(Debug, Default)]
pub struct Probe {
    /// Every place that can be written is memory.
    pub closed: bool,
    pub problems: Vec<String>,
    pub core_dumps_off: bool,
}

/// Reads `/proc/self/mountinfo`: a mount that can be written and isn't memory is a hole.
pub fn holes(mountinfo: &str, home: &str) -> Vec<String> {
    let mut holes = Vec::new();
    let mut home_is_memory = false;
    for line in mountinfo.lines() {
        let Some((left, right)) = line.split_once(" - ") else { continue };
        let l: Vec<&str> = left.split(' ').collect();
        let r: Vec<&str> = right.split(' ').collect();
        if l.len() < 6 || r.is_empty() {
            continue;
        }
        let (point, opts, fs) = (l[4], l[5], r[0]);
        let writable = opts.split(',').any(|o| o == "rw") && r.get(2).is_none_or(|s| s.split(',').any(|o| o == "rw"));
        if point == home && fs == "tmpfs" {
            home_is_memory = true;
        }
        if writable && !MEMORY_FS.contains(&fs) {
            holes.push(format!("{point} can be written and isn't memory ({fs})"));
        }
    }
    if !home_is_memory {
        holes.push(format!("{home} is not an empty folder in memory"));
    }
    holes
}

/// The swap limit of the group a process is in, read from outside the box. "0" means
/// the kernel may not swap it. This is how "blocked" is checked instead of assumed.
pub fn swap_max_of(pid: u32) -> Option<String> {
    let cg = std::fs::read_to_string(format!("/proc/{pid}/cgroup")).ok()?;
    let path = cg.lines().find_map(|l| l.strip_prefix("0::"))?.trim();
    if !path.ends_with(".scope") {
        return None;
    }
    std::fs::read_to_string(format!("/sys/fs/cgroup{path}/memory.swap.max")).ok().map(|t| t.trim().to_string())
}

/// Run inside the box, by the engine at every start and by the self-test.
pub fn probe() -> Probe {
    let home = std::env::var("HOME").unwrap_or_default();
    let mut problems = match std::fs::read_to_string("/proc/self/mountinfo") {
        Ok(t) => holes(&t, &home),
        Err(e) => vec![format!("can't read the list of mounts: {e}")],
    };
    if std::env::var(MARK).is_err() {
        problems.push("not started by phosphor-search".into());
    }
    // Belt and braces: really try. A file that can be made on the disk is a failure whatever the list says.
    for dir in ["/usr", "/etc", "/var", "/opt", "/home", "/"] {
        let p = Path::new(dir).join(format!(".phosphor-search-probe-{}", std::process::id()));
        if std::fs::write(&p, b"x").is_ok() {
            let _ = std::fs::remove_file(&p);
            problems.push(format!("a file could be written in {dir}"));
        }
    }
    let mut lim = libc::rlimit { rlim_cur: 1, rlim_max: 1 };
    let core_dumps_off = unsafe { libc::getrlimit(libc::RLIMIT_CORE, &mut lim) } == 0 && lim.rlim_max == 0;
    Probe { closed: problems.is_empty(), problems, core_dumps_off }
}

/// A running box, and what it says.
pub struct Running {
    pub child: Child,
    messages: mpsc::Receiver<Msg>,
}

/// Starts the engine in a box and hands it its job on standard input.
pub fn spawn(program: &Path, setup: &Setup, debug: bool) -> Result<Running, String> {
    let host = Host::read();
    let opts = Opts { program: program.to_string_lossy().into_owned(), args: vec![], display: true, sound: setup.sound };
    let mut argv = plan(&host, &opts)?;
    if setup.swap == Swap::Blocked {
        argv = no_swap(argv);
    }
    let mut cmd = Command::new(&argv[0]);
    cmd.args(&argv[1..]).stdin(Stdio::piped()).stdout(Stdio::piped());
    // What the engine and its libraries print can name sites. From a desktop launcher that
    // would end up in the journal, on disk. So it goes nowhere unless someone asks (--debug).
    cmd.stderr(if debug { Stdio::inherit() } else { Stdio::null() });
    unsafe {
        cmd.pre_exec(|| {
            let none = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
            libc::setrlimit(libc::RLIMIT_CORE, &none);
            Ok(())
        });
    }
    let mut child = cmd.spawn().map_err(|e| format!("The box couldn't be started: {e}"))?;
    let mut setup = setup.clone();
    if setup.swap == Swap::Blocked {
        // systemd-run moves itself into the new group and then becomes bubblewrap. Look at
        // the group it really ended up in before telling anyone that swap is blocked.
        // The limit is written a moment after the process is moved, so "not yet" is not "no".
        let until = Instant::now() + Duration::from_secs(3);
        let mut seen = None;
        while seen.as_deref() != Some("0") && Instant::now() < until && matches!(child.try_wait(), Ok(None)) {
            seen = swap_max_of(child.id());
            if seen.as_deref() != Some("0") {
                std::thread::sleep(Duration::from_millis(20));
            }
        }
        if seen.as_deref() != Some("0") {
            setup.swap = Swap::Open { why: "the swap limit didn't take".into() };
        }
    }
    if let Some(mut stdin) = child.stdin.take() {
        let line = serde_json::to_string(&setup).map_err(|e| e.to_string())?;
        // If the engine is already gone, the wait below says so.
        let _ = stdin.write_all(line.as_bytes()).and_then(|()| stdin.write_all(b"\n"));
    }
    let out = child.stdout.take().ok_or("no pipe")?;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            // Anything that isn't one of ours is dropped unread.
            if let Some(m) = line.strip_prefix('\u{1e}').and_then(|l| serde_json::from_str::<Msg>(l).ok()) {
                if tx.send(m).is_err() {
                    break;
                }
            }
        }
    });
    Ok(Running { child, messages: rx })
}

impl Running {
    /// The next message, or None when the box has ended or the time is up.
    pub fn next(&mut self, wait: Option<Duration>) -> Option<Msg> {
        match wait {
            Some(d) => self.messages.recv_timeout(d).ok(),
            None => self.messages.recv().ok(),
        }
    }

    /// Ends the box now. Everything in it is gone with its last process.
    pub fn end(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }

    /// Waits for the box to end by itself, but not forever.
    pub fn finish(&mut self, patience: Duration) {
        let until = Instant::now() + patience;
        while Instant::now() < until {
            if matches!(self.child.try_wait(), Ok(Some(_)) | Err(_)) {
                return;
            }
            std::thread::sleep(Duration::from_millis(30));
        }
        self.end();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn host() -> Host {
        Host {
            uid: 1000,
            home: "/home/dan".into(),
            runtime: "/run/user/1000".into(),
            wayland: Some(("/run/user/1000/wayland-0".into(), "wayland-0".into())),
            links: vec![("usr/bin".into(), "/bin".into())],
            pulse: Some("/run/user/1000/pulse/native".into()),
            resolv: Some("/run/NetworkManager/resolv.conf".into()),
            fontcache: true,
            machine_id: true,
            cpu: true,
            env: vec![("LANG".into(), "en_US.UTF-8".into())],
            ..Default::default()
        }
    }

    fn opts() -> Opts {
        Opts { program: "/usr/libexec/phosphor-search-window".into(), args: vec![], display: true, sound: false }
    }

    fn has(a: &[String], seq: &[&str]) -> bool {
        a.windows(seq.len()).any(|w| w.iter().zip(seq).all(|(x, y)| x == y))
    }

    #[test]
    fn the_box_gets_the_system_read_only_and_an_empty_home() {
        let a = plan(&host(), &opts()).unwrap();
        assert!(has(&a, &["--ro-bind", "/usr", "/usr"]) && has(&a, &["--ro-bind", "/etc", "/etc"]));
        assert!(has(&a, &["--tmpfs", "/home/dan"]) && has(&a, &["--tmpfs", "/tmp"]) && has(&a, &["--tmpfs", "/run"]));
        assert!(has(&a, &["--ro-bind", "/run/user/1000/wayland-0", "/run/user/1000/wayland-0"]));
        assert!(has(&a, &["--ro-bind", "/dev/null", "/etc/machine-id"]));
        assert!(has(&a, &["--ro-bind", CPU, CPU]) && !has(&a, &["--ro-bind", "/sys", "/sys"]));
        assert!(a.contains(&"--die-with-parent".to_string()) && a.contains(&"--clearenv".to_string()));
        // Never a writable mount of anything on disk, and never the whole root.
        assert!(!a.iter().any(|x| x == "--bind" || x == "--dev-bind" || x == "--bind-try" || x == "--share-net"));
        assert!(!has(&a, &["--ro-bind", "/", "/"]) && !has(&a, &["--ro-bind", "/home"]));
    }

    #[test]
    fn the_root_is_closed_after_the_last_mount() {
        let a = plan(&host(), &opts()).unwrap();
        let ro = a.iter().position(|x| x == "--remount-ro").unwrap();
        let last_mount = a.iter().rposition(|x| ["--ro-bind", "--tmpfs", "--dir", "--symlink", "--proc", "--dev"].contains(&x.as_str())).unwrap();
        assert!(last_mount < ro, "{a:?}");
        assert_eq!(a.last().unwrap(), "/usr/libexec/phosphor-search-window");
    }

    #[test]
    fn only_a_short_list_of_variables_gets_in() {
        let mut h = host();
        h.env = std::env::vars().filter(|(k, _)| passes(k)).collect();
        for k in ["SSH_AUTH_SOCK", "DBUS_SESSION_BUS_ADDRESS", "GNOME_KEYRING_CONTROL", "LD_PRELOAD", "HISTFILE", "XAUTHORITY", "PATH"] {
            assert!(!passes(k), "{k}");
        }
        assert!(passes("LANG") && passes("LC_TIME") && passes("TZ"));
        let a = plan(&h, &opts()).unwrap();
        assert!(has(&a, &["--setenv", MARK, "1"]) && has(&a, &["--setenv", "HOME", "/home/dan"]) && has(&a, &["--setenv", "GSK_RENDERER", "cairo"]));
        assert!(!a.iter().any(|x| x.contains("DBUS_SESSION") || x.contains("SSH_AUTH")));
    }

    #[test]
    fn sound_is_a_door_that_stays_shut_until_asked() {
        let a = plan(&host(), &opts()).unwrap();
        assert!(!a.iter().any(|x| x.contains("pulse")));
        let a = plan(&host(), &Opts { sound: true, ..opts() }).unwrap();
        assert!(has(&a, &["--ro-bind", "/run/user/1000/pulse/native", "/run/user/1000/pulse/native"]));
        assert!(has(&a, &["--setenv", "PULSE_SERVER", "unix:/run/user/1000/pulse/native"]));
    }

    #[test]
    fn a_build_folder_is_let_in_read_only_and_a_strange_home_is_refused() {
        let o = Opts { program: "/home/dan/src/target/release/phosphor-search-window".into(), ..opts() };
        let a = plan(&host(), &o).unwrap();
        let (home, build) = (a.iter().position(|x| x == "/home/dan").unwrap(), a.iter().position(|x| x == "/home/dan/src/target/release").unwrap());
        assert!(home < build && has(&a, &["--ro-bind", "/home/dan/src/target/release", "/home/dan/src/target/release"]));
        for bad in ["", "/", "relative", "/usr/home", "/run/user/1000", "/tmp/x", "/etc"] {
            assert!(plan(&Host { home: bad.into(), ..host() }, &opts()).is_err(), "{bad}");
        }
        assert!(plan(&Host { wayland: None, ..host() }, &opts()).is_err());
        assert!(plan(&Host { wayland: None, ..host() }, &Opts { display: false, ..opts() }).is_ok());
    }

    #[test]
    fn a_writable_disk_is_a_hole() {
        let good = "\
100 90 0:50 / / ro,relatime - tmpfs tmpfs rw,mode=755
101 100 8:2 /usr /usr ro,nosuid,nodev,relatime - xfs /dev/sda2 rw,attr2
102 100 8:2 /etc /etc ro,relatime - xfs /dev/sda2 rw
103 100 0:51 / /tmp rw,nosuid,nodev,relatime - tmpfs tmpfs rw
104 100 0:52 / /home/dan rw,nosuid,nodev,relatime - tmpfs tmpfs rw,mode=700
105 100 0:53 / /proc rw,nosuid,nodev,noexec,relatime - proc proc rw
106 100 0:6 /null /dev/null rw,nosuid - devtmpfs devtmpfs rw
107 100 0:22 /devices/system/cpu /sys/devices/system/cpu ro,relatime - sysfs sysfs rw";
        assert_eq!(holes(good, "/home/dan"), Vec::<String>::new());
        let bad = format!("{good}\n108 100 8:3 /dan/Downloads /home/dan/Downloads rw,relatime shared:1 - ext4 /dev/sda3 rw");
        assert_eq!(holes(&bad, "/home/dan").len(), 1);
        assert_eq!(holes(&good.replace("0:52 / /home/dan rw,nosuid,nodev,relatime - tmpfs", "8:3 / /home/dan rw - xfs"), "/home/dan").len(), 2);
        // A read-only filesystem mounted "rw" still can't be written.
        assert!(holes(&format!("{good}\n109 100 7:0 / /mnt rw - squashfs /dev/loop0 ro"), "/home/dan").is_empty());
    }

    #[test]
    fn compressed_memory_is_not_a_disk() {
        let head = "Filename\t\t\t\tType\t\tSize\t\tUsed\t\tPriority\n";
        assert!(!disk_swap(head));
        assert!(!disk_swap(&format!("{head}/dev/zram0                              partition\t8388604\t\t0\t\t100\n")));
        assert!(disk_swap(&format!("{head}/dev/dm-1                               partition\t8388604\t\t0\t\t-2\n")));
        assert!(disk_swap(&format!("{head}/dev/zram0 partition 1 0 100\n/swapfile file 1 0 -2\n")));
    }

    #[test]
    fn no_swap_wraps_the_same_command() {
        let a = no_swap(vec!["/usr/bin/bwrap".into(), "--x".into()]);
        assert!(has(&a, &["-p", "MemorySwapMax=0", "--", "/usr/bin/bwrap", "--x"]) && a[0] == SYSTEMD_RUN);
    }
}
