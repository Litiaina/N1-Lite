use n1_lite::core::storage_pool::{StoragePool, read_member, write_member};
use n1_lite::settings::{
    constants::{CONFIG_FILE, ENV_FILE},
    create_config::create_default_config_ini,
    create_env::create_env_file,
};
use std::{fs, path::PathBuf};

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!("n1-lite-product-{}", ulid::Ulid::new()));
        fs::create_dir(&root).unwrap();
        Self(root)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn configuration_and_credentials_have_independent_product_defaults() {
    let fixture = Fixture::new();
    assert_eq!(CONFIG_FILE, "n1_lite_config.ini");
    assert_eq!(ENV_FILE, "n1_lite.env");
    create_default_config_ini(fixture.0.join(CONFIG_FILE)).unwrap();
    create_env_file(fixture.0.join(ENV_FILE)).unwrap();

    let config = ini::Ini::load_from_file(fixture.0.join(CONFIG_FILE)).unwrap();
    let server = config.section(Some("server")).unwrap();
    assert_eq!(server.get("https_port"), Some("51001"));
    assert_eq!(server.get("native_port"), Some("51002"));

    let env = fs::read_to_string(fixture.0.join(ENV_FILE)).unwrap();
    let keys: Vec<_> = env
        .lines()
        .filter_map(|line| line.split_once('='))
        .collect();
    assert!(!keys.is_empty());
    assert!(keys.iter().all(|(key, _)| key.starts_with("N1_LITE_")));
    for required in ["JWT_SECRET", "AUTH_KEY", "MASTER_KEY", "ADMIN_KEY"] {
        assert!(
            keys.iter()
                .any(|(key, _)| *key == format!("N1_LITE_{required}"))
        );
    }
    assert!(!fixture.0.join("n1_config.ini").exists());
    assert!(!fixture.0.join("n1.env").exists());
}

#[test]
fn link_member_is_refused_without_writing_ncx_identity_or_shards() {
    let fixture = Fixture::new();
    let marker = fixture.0.join(".n1-arc-pool.json");
    let payload = b"foreign LINK marker; this engine must not parse or alter it";
    fs::write(&marker, payload).unwrap();
    let pool = StoragePool {
        id: "A".into(),
        generation: 1,
        data_shards: 1,
        parity_shards: 0,
        roots: vec![fixture.0.clone()],
        members: vec!["lite-member".into()],
        legacy_roots: vec![fixture.0.clone()],
        sealed: false,
    };
    assert!(read_member(&fixture.0).unwrap_err().contains("N1 LINK"));
    assert!(write_member(&pool, 0).unwrap_err().contains("N1 LINK"));
    assert_eq!(fs::read(marker).unwrap(), payload);
    assert_eq!(fs::read_dir(&fixture.0).unwrap().count(), 1);
}
