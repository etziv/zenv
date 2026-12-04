use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use zenv_core::app_core::Core;
use zenv_core::control;
use zenv_core::paths::AppPaths;
use zenv_core::port_manager;
use zenv_core::runtime_catalog::ComponentId;
use zenv_core::runtime_manager;
use zenv_core::service_manager::{Health, ServiceInput};

fn add(core: &Core, name: &str, component: ComponentId, root: &str, data_dir: &Path) -> (String, u16) {
    let inst = runtime_manager::register(&core.db, component, Path::new(root)).unwrap();
    let port = port_manager::suggest_free_port().unwrap();
    let input = ServiceInput {
        name: name.into(),
        installation_id: inst.id,
        listen_address: "127.0.0.1".into(),
        http_port: port,
        autostart: false,
        data_dir: Some(data_dir.display().to_string()),
        https_port: None,
    };
    (core.services.create(&input).unwrap().id, port)
}

fn ask(pipe: &str, line: &str) -> Result<String, String> {
    control::decode_reply(&control::call(pipe, line).unwrap())
}

fn accepts(port: u16) -> bool {
    TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], port)), Duration::from_millis(200)).is_ok()
}

#[test]
#[ignore = "QA: requires ZENV_TEST_MYSQL_ROOT and ZENV_TEST_REDIS"]
fn qa_control_edge_cases() {
    let env = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("set {k}"));
    let home = tempfile::tempdir().unwrap();
    let dbs = tempfile::tempdir().unwrap();
    let core = Arc::new(Core::initialize(AppPaths::new(home.path())).unwrap());
    let (my, my_port) = add(&core, "MySQL QA", ComponentId::Mysql, &env("ZENV_TEST_MYSQL_ROOT"), &dbs.path().join("mysql"));
    let (_redis, redis_port) = add(&core, "Cache  Two", ComponentId::Redis, &env("ZENV_TEST_REDIS"), &dbs.path().join("redis"));
    core.services.initialize_data_dir(&my).expect("mysqld --initialize-insecure");

    let pipe = format!(r"\\.\pipe\zenv-control-qa-{}", std::process::id());
    let served = core.clone();
    zenv_core::platform::serve_pipe(&pipe, move |line| control::encode_reply(&control::handle(&served, line))).unwrap();

    let holder = TcpListener::bind(("127.0.0.1", redis_port)).unwrap();
    let held = ask(&pipe, &format!("start {redis_port}"));
    assert!(held.is_err(), "start on a held port must fail: {held:?}");
    holder.set_nonblocking(true).unwrap();
    assert!(accepts(redis_port), "the other program still holds the port");
    drop(holder);

    assert!(ask(&pipe, "status Cache  Two").is_ok());
    assert!(ask(&pipe, "status cache two").is_ok());

    let first_pipe = pipe.clone();
    let first = std::thread::spawn(move || ask(&first_pipe, "start mysql"));
    let deadline = Instant::now() + Duration::from_secs(60);
    while core.services.status(&my).unwrap().health != Health::Running {
        assert!(Instant::now() < deadline, "mysqld never spawned");
        std::thread::sleep(Duration::from_millis(5));
    }
    let second_status = ask(&pipe, "status mysql").unwrap();
    let second_start = ask(&pipe, "start mysql");
    let up_after = accepts(my_port);
    assert!(second_status.contains("busy") || accepts(my_port), "a starting MySQL must not look running: {second_status}");
    let settled = [format!("MySQL QA is running on port {my_port}."), format!("MySQL QA is already running on port {my_port}.")];
    assert!(second_start.as_ref().is_ok_and(|t| settled.contains(t)), "{second_start:?}");
    assert!(up_after, "the second start answered before MySQL accepted connections");
    assert_eq!(first.join().unwrap(), Ok(format!("MySQL QA started on port {my_port}.")));

    core.stop_service(&my).unwrap();
    let again_pipe = pipe.clone();
    let again = std::thread::spawn(move || ask(&again_pipe, "start mysql"));
    while !core.services.is_busy(&my) {
        std::thread::sleep(Duration::from_millis(5));
    }
    let stopping = Instant::now();
    core.stop_service(&my).unwrap();
    let reply = again.join().unwrap();
    assert!(stopping.elapsed() < Duration::from_secs(40), "stop waited for the start: {:?}", stopping.elapsed());
    assert!(reply.as_ref().map_or_else(|e| e.contains("was stopped while it was starting"), |_| true), "{reply:?}");
    assert_eq!(core.services.status(&my).unwrap().health, Health::Stopped);
    core.shutdown();
}

#[cfg(windows)]
#[test]
fn qa_zenv_dying_mid_request_gives_a_clear_reply() {
    let pipe = format!(r"\\.\pipe\zenv-control-qa-dies-{}", std::process::id());
    zenv_core::platform::serve_pipe(&pipe, |_| panic!("Zenv quit while answering")).unwrap();
    let raw = control::call(&pipe, "start mysql");
    let decoded = raw.as_deref().map(control::decode_reply);
    let Ok(Err(text)) = decoded else { panic!("expected an error reply, got {decoded:?}") };
    assert!(text.starts_with("Zenv closed the connection before answering"), "{text:?}");
}

#[test]
#[ignore = "QA: requires ZENV_TEST_REDIS"]
fn qa_start_by_name_stops_a_running_service_on_the_same_port() {
    let redis = std::env::var("ZENV_TEST_REDIS").expect("set ZENV_TEST_REDIS");
    let home = tempfile::tempdir().unwrap();
    let dbs = tempfile::tempdir().unwrap();
    let core = Arc::new(Core::initialize(AppPaths::new(home.path())).unwrap());
    let (a, port) = add(&core, "Cache A", ComponentId::Redis, &redis, &dbs.path().join("a"));
    let input = ServiceInput {
        name: "Cache B".into(),
        installation_id: core.services.get(&a).unwrap().installation_id,
        listen_address: "127.0.0.1".into(),
        http_port: port,
        autostart: false,
        data_dir: Some(dbs.path().join("b").display().to_string()),
        https_port: None,
    };
    core.services.create(&input).unwrap();
    let pipe = format!(r"\\.\pipe\zenv-control-qa-rival-{}", std::process::id());
    let served = core.clone();
    zenv_core::platform::serve_pipe(&pipe, move |line| control::encode_reply(&control::handle(&served, line))).unwrap();
    assert!(ask(&pipe, "start Cache A").is_ok());
    let reply = ask(&pipe, "start Cache B");
    let a_after = core.services.status(&a).unwrap().health;
    core.shutdown();
    assert_eq!(a_after, Health::Running, "an agent's start stopped another running service: {reply:?}");
    assert!(reply.unwrap_err().starts_with("Cache B shares port"));
}
