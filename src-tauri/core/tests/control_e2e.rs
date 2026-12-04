use std::path::Path;
use std::process::Command;
use std::sync::Arc;

use zenv_core::app_core::Core;
use zenv_core::control;
use zenv_core::paths::AppPaths;
use zenv_core::port_manager;
use zenv_core::process_manager::ProcessState;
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

fn crash(core: &Core, id: &str, port: u16) {
    let ProcessState::Running { pid, .. } = core.services.status(id).unwrap().process else { panic!("{id} is not running") };
    let out = Command::new("taskkill").args(["/F", "/T", "/PID", &pid.to_string()]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    while core.services.status(id).unwrap().health != Health::Failed
        || std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(200)).is_ok()
    {
        assert!(std::time::Instant::now() < deadline, "{id} never went down");
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

#[test]
#[ignore = "requires ZENV_TEST_MYSQL_ROOT and ZENV_TEST_REDIS"]
fn an_agent_restarts_a_crashed_database_through_the_pipe() {
    let env = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("set {k}"));
    let home = tempfile::tempdir().unwrap();
    let dbs = tempfile::tempdir().unwrap();
    let core = Arc::new(Core::initialize(AppPaths::new(home.path())).unwrap());
    let (my, my_port) = add(&core, "MySQL Test", ComponentId::Mysql, &env("ZENV_TEST_MYSQL_ROOT"), &dbs.path().join("mysql"));
    let (_redis, redis_port) = add(&core, "Redis Test", ComponentId::Redis, &env("ZENV_TEST_REDIS"), &dbs.path().join("redis"));
    core.services.initialize_data_dir(&my).expect("mysqld --initialize-insecure");

    let pipe = format!(r"\\.\pipe\zenv-control-e2e-{}", std::process::id());
    let served = core.clone();
    zenv_core::platform::serve_pipe(&pipe, move |line| control::encode_reply(&control::handle(&served, line))).unwrap();

    let list = ask(&pipe, "list").unwrap();
    assert!(list.contains("MySQL Test") && list.contains("Redis Test") && list.contains("stopped"), "{list}");
    assert_eq!(ask(&pipe, "start mysql").unwrap(), format!("MySQL Test started on port {my_port}."));
    assert_eq!(ask(&pipe, &format!("start {my_port}")).unwrap(), format!("MySQL Test is already running on port {my_port}."));
    assert!(ask(&pipe, "status redis").unwrap().ends_with("stopped"));
    assert_eq!(ask(&pipe, &format!("start :{redis_port}")).unwrap(), format!("Redis Test started on port {redis_port}."));

    crash(&core, &my, my_port);
    assert!(ask(&pipe, "status MySQL Test").unwrap().contains("failed"), "a crash shows as failed");
    assert_eq!(ask(&pipe, "start mysql").unwrap(), format!("MySQL Test started on port {my_port}."));
    assert!(core.services.probe(&my).unwrap().starts_with("MySQL "), "it accepts connections again");

    let err = ask(&pipe, "start postgresql").unwrap_err();
    assert!(err.starts_with("No service matches \"postgresql\""), "{err}");
    assert!(ask(&pipe, "stop mysql").unwrap_err().starts_with("usage: zenvctl"));
    core.shutdown();
}
