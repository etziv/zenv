use crate::app_core::Core;
use crate::service_manager::{Health, ServiceStatus};

pub const USAGE: &str = "usage: zenvctl list | status <service> | start <service>
  <service>: a service's name (\"MySQL 9.7\"), kind (mysql, postgresql, redis, apache, ...), port (3306) or id";

#[derive(Debug, PartialEq, Eq)]
pub enum Request {
    List,
    Status(String),
    Start(String),
}

impl Request {
    pub fn parse(line: &str) -> Result<Request, String> {
        let mut words = line.split_whitespace();
        let op = words.next().unwrap_or_default();
        let target = words.collect::<Vec<_>>().join(" ");
        match (op, target.is_empty()) {
            ("list", true) => Ok(Request::List),
            ("status", false) => Ok(Request::Status(target)),
            ("start", false) => Ok(Request::Start(target)),
            _ => Err(USAGE.into()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub port: u16,
    pub health: Health,
    pub busy: bool,
}

impl Entry {
    fn of(s: &ServiceStatus, core: &Core) -> Self {
        let busy = core.services.is_busy(&s.service.id);
        Entry { id: s.service.id.clone(), name: s.service.name.clone(), kind: s.service.component.as_str().into(), port: s.service.http_port, health: s.health, busy }
    }

    fn state(&self) -> &'static str {
        if self.busy {
            return "busy (starting or stopping, not accepting connections yet)";
        }
        health_word(self.health)
    }
}

const BUSY_WAIT: std::time::Duration = std::time::Duration::from_secs(200);

fn health_word(h: Health) -> &'static str {
    match h {
        Health::Running => "running",
        Health::Stopped => "stopped",
        Health::Failed => "failed (exited on its own)",
    }
}

fn row(e: &Entry) -> String {
    format!("{:<22} {:<11} :{:<6} {}", e.name, e.kind, e.port, e.state())
}

pub fn table(entries: &[Entry]) -> String {
    if entries.is_empty() {
        return "No services yet: add them in Zenv.".into();
    }
    entries.iter().map(row).collect::<Vec<_>>().join("\n")
}

fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn pick<'a>(entries: &'a [Entry], query: &str) -> Result<&'a Entry, String> {
    let q = query.trim();
    let port = q.trim_start_matches(':').parse::<u16>().ok();
    let rules: [&dyn Fn(&Entry) -> bool; 4] = [
        &|e| e.id == q,
        &|e| squash(&e.name).eq_ignore_ascii_case(q),
        &|e| Some(e.port) == port,
        &|e| e.kind.eq_ignore_ascii_case(q),
    ];
    for rule in rules {
        let found: Vec<&Entry> = entries.iter().filter(|e| rule(e)).collect();
        match found.as_slice() {
            [] => continue,
            [one] => return Ok(one),
            many => {
                let list = many.iter().map(|e| row(e)).collect::<Vec<_>>().join("\n");
                return Err(format!("\"{q}\" matches {} services; name one, or give its port:\n{list}", many.len()));
            }
        }
    }
    Err(format!("No service matches \"{q}\". Services in Zenv:\n{}", table(entries)))
}

pub fn handle(core: &Core, line: &str) -> Result<String, String> {
    let request = Request::parse(line)?;
    let statuses = core.services.statuses().map_err(|e| format!("Zenv could not read its services: {e}"))?;
    let entries: Vec<Entry> = statuses.iter().map(|s| Entry::of(s, core)).collect();
    match request {
        Request::List => Ok(table(&entries)),
        Request::Status(q) => pick(&entries, &q).map(row),
        Request::Start(q) => {
            let e = pick(&entries, &q)?;
            if e.busy {
                return wait_until_settled(core, e);
            }
            if e.health == Health::Running {
                return Ok(format!("{} is already running on port {}.", e.name, e.port));
            }
            let component = core.services.get(&e.id).map_err(|err| format!("Zenv could not read {}: {err}", e.name))?.component;
            let runs_behind = crate::web_server::adapter_for(component).is_some_and(|a| a.supports_sites());
            let rivals = core.services.running_rivals(&e.id).map_err(|err| format!("Zenv could not check port {}: {err}", e.port))?;
            if let (Some(r), false) = (rivals.first(), runs_behind) {
                return Err(format!(
                    "{} shares port {} with {}, which is running; starting {} would stop it. Start it in Zenv if that is what the user wants.",
                    e.name, e.port, r.name, e.name
                ));
            }
            tracing::info!(service = %e.name, "start requested from the command line");
            let status = core.start_service(&e.id).map_err(|err| format!("Could not start {}: {err}", e.name))?;
            match status.health {
                Health::Running => Ok(format!("{} started on port {}.", e.name, e.port)),
                h => Err(format!("{} did not start: it is {}. Its log is on the Logs page in Zenv.", e.name, health_word(h))),
            }
        }
    }
}

fn wait_until_settled(core: &Core, e: &Entry) -> Result<String, String> {
    let deadline = std::time::Instant::now() + BUSY_WAIT;
    while core.services.is_busy(&e.id) && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    let status = core.services.status(&e.id).map_err(|err| format!("Zenv could not read {}: {err}", e.name))?;
    let now = Entry::of(&status, core);
    match (now.busy, now.health) {
        (false, Health::Running) => Ok(format!("{} is running on port {}.", e.name, e.port)),
        _ => Err(format!("{} is {} after another start of it. Its log is on the Logs page in Zenv.", e.name, now.state())),
    }
}

pub fn encode_reply(reply: &Result<String, String>) -> String {
    match reply {
        Ok(text) => format!("ok\n{text}"),
        Err(text) => format!("error\n{text}"),
    }
}

const ERROR_PIPE_BUSY: i32 = 231;
#[cfg(windows)]
const SECURITY_IDENTIFICATION: u32 = 0x0001_0000;

fn open_pipe(pipe: &str) -> std::io::Result<std::fs::File> {
    let mut options = std::fs::OpenOptions::new();
    options.read(true).write(true);
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::security_qos_flags(&mut options, SECURITY_IDENTIFICATION);
    options.open(pipe)
}

#[cfg(windows)]
fn served_by_this_user(pipe: &std::fs::File) -> std::io::Result<()> {
    let server = crate::platform::pipe_server_user_sid(pipe).map_err(std::io::Error::other)?;
    if server == crate::platform::current_user_sid().map_err(std::io::Error::other)? {
        return Ok(());
    }
    Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "the program answering on Zenv's pipe runs as another user; not trusting it"))
}

pub fn call(pipe: &str, request: &str) -> std::io::Result<String> {
    use std::io::{Read, Write};
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let mut file = loop {
        match open_pipe(pipe) {
            Err(e) if e.raw_os_error() == Some(ERROR_PIPE_BUSY) && std::time::Instant::now() < deadline => {
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            opened => break opened?,
        }
    };
    #[cfg(windows)]
    served_by_this_user(&file)?;
    file.write_all(format!("{request}\n").as_bytes())?;
    let mut reply = String::new();
    file.read_to_string(&mut reply)?;
    Ok(reply)
}

pub fn decode_reply(raw: &str) -> Result<String, String> {
    if raw.is_empty() {
        return Err("Zenv closed the connection before answering; check the service in Zenv.".into());
    }
    match raw.split_once('\n') {
        Some(("ok", text)) => Ok(text.into()),
        Some(("error", text)) => Err(text.into()),
        _ => Err(format!("Zenv sent an unexpected reply: {raw}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(id: &str, name: &str, kind: &str, port: u16) -> Entry {
        Entry { id: id.into(), name: name.into(), kind: kind.into(), port, health: Health::Stopped, busy: false }
    }

    fn sample() -> Vec<Entry> {
        vec![
            e("a1", "MySQL 9.7", "mysql", 3306),
            e("a2", "MySQL 9.3", "mysql", 3308),
            e("a3", "MySQL 8.0", "mysql", 3307),
            e("b1", "Redis 8", "redis", 6379),
            e("c1", "Apache", "apache", 80),
        ]
    }

    #[test]
    fn parses_the_three_requests_and_refuses_the_rest() {
        assert_eq!(Request::parse("list"), Ok(Request::List));
        assert_eq!(Request::parse("status  MySQL   9.7 "), Ok(Request::Status("MySQL 9.7".into())));
        assert_eq!(Request::parse("start mysql"), Ok(Request::Start("mysql".into())));
        for bad in ["", "start", "status", "list mysql", "stop mysql", "rm -rf"] {
            assert_eq!(Request::parse(bad), Err(USAGE.into()), "{bad:?}");
        }
    }

    #[test]
    fn picks_by_id_name_port_or_kind() {
        let s = sample();
        assert_eq!(pick(&s, "a2").unwrap().name, "MySQL 9.3");
        assert_eq!(pick(&s, "mysql 9.7").unwrap().id, "a1");
        assert_eq!(pick(&s, "3307").unwrap().id, "a3");
        assert_eq!(pick(&s, ":6379").unwrap().id, "b1");
        assert_eq!(pick(&s, "REDIS").unwrap().id, "b1");
    }

    #[test]
    fn a_kind_shared_by_several_services_names_them_all() {
        let err = pick(&sample(), "mysql").unwrap_err();
        assert!(err.starts_with("\"mysql\" matches 3 services"), "{err}");
        for port in [":3306", ":3307", ":3308"] {
            assert!(err.contains(port), "{err}");
        }
        assert!(!err.contains("Redis"), "{err}");
    }

    #[test]
    fn an_unknown_service_lists_what_exists() {
        let err = pick(&sample(), "postgresql").unwrap_err();
        assert!(err.starts_with("No service matches \"postgresql\""), "{err}");
        assert!(err.contains("Redis 8"), "{err}");
        assert_eq!(table(&[]), "No services yet: add them in Zenv.");
    }

    #[test]
    fn replies_survive_the_wire() {
        for reply in [Ok("a\nb".to_string()), Err("x".to_string()), Ok(String::new())] {
            assert_eq!(decode_reply(&encode_reply(&reply)), reply);
        }
        assert!(decode_reply("garbage").is_err());
        assert_eq!(decode_reply(""), Err("Zenv closed the connection before answering; check the service in Zenv.".into()));
    }

    #[test]
    fn names_match_however_their_spaces_were_typed_and_busy_shows() {
        let mut s = vec![e("x1", "Cache  Two", "redis", 6390)];
        assert_eq!(pick(&s, "cache two").unwrap().id, "x1");
        s[0].busy = true;
        assert!(table(&s).ends_with("busy (starting or stopping, not accepting connections yet)"), "{}", table(&s));
    }

    #[cfg(windows)]
    fn test_pipe(tag: &str) -> String {
        format!(r"\\.\pipe\zenv-test-{tag}-{}", std::process::id())
    }

    #[cfg(windows)]
    #[test]
    fn the_pipe_answers_each_client_and_refuses_a_second_owner() {
        let name = test_pipe("roundtrip");
        crate::platform::serve_pipe(&name, |line| format!("got {line}")).unwrap();
        assert!(crate::platform::serve_pipe(&name, |_| String::new()).is_err());
        let clients: Vec<_> = (0..4).map(|i| {
            let name = name.clone();
            std::thread::spawn(move || call(&name, &format!("start {i}")).unwrap())
        }).collect();
        let mut replies: Vec<String> = clients.into_iter().map(|c| c.join().unwrap()).collect();
        replies.sort();
        assert_eq!(replies, ["got start 0", "got start 1", "got start 2", "got start 3"]);
    }

    #[cfg(windows)]
    #[test]
    fn the_pipe_drops_an_oversized_request_and_a_missing_pipe_is_not_found() {
        let name = test_pipe("oversized");
        crate::platform::serve_pipe(&name, |_| "never".into()).unwrap();
        assert_eq!(call(&name, &"x".repeat(70 * 1024)).unwrap_or_default(), "");
        assert_eq!(call(&name, "list").unwrap(), "never");
        let missing = call(&test_pipe("missing"), "list").unwrap_err();
        assert_eq!(missing.kind(), std::io::ErrorKind::NotFound);
    }
}
