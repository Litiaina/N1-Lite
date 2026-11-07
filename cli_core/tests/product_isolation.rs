use n1_lite_cli_core::client::{get_base_url, get_secret};
use std::{fs, process::Command};

#[test]
fn lite_uses_only_its_own_configuration_and_credentials() {
    const CHILD: &str = "N1_LITE_CONFIG_ISOLATION_CHILD";
    if std::env::var_os(CHILD).is_some() {
        assert_eq!(get_base_url(None), "https://127.0.0.1:51001");
        assert_eq!(get_secret(None).unwrap(), "lite-secret");
        fs::write(
            "n1_lite_config.ini",
            "[server]\nhost=127.0.0.1\nhttps_port=51011\n",
        )
        .unwrap();
        assert_eq!(get_base_url(None), "https://127.0.0.1:51011");
        return;
    }

    let root = std::env::temp_dir().join(format!(
        "n1-lite-client-isolation-{}-{:?}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let foreign = b"[server]\nhost=127.0.0.1\nhttps_port=50001\n";
    for name in ["config.ini", "n1_config.ini"] {
        fs::write(root.join(name), foreign).unwrap();
    }
    let output = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "lite_uses_only_its_own_configuration_and_credentials",
            "--nocapture",
        ])
        .current_dir(&root)
        .env(CHILD, "1")
        .env("N1_MASTER_KEY", "foreign-secret")
        .env("N1_LITE_MASTER_KEY", "lite-secret")
        .output()
        .unwrap();
    let retained: Vec<_> = ["config.ini", "n1_config.ini"]
        .iter()
        .map(|name| fs::read(root.join(name)).unwrap())
        .collect();
    fs::remove_dir_all(root).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(retained.iter().all(|bytes| bytes == foreign));
}
