//! The committed generated code of `fs-core-contract` is what its schemas generate (one file per schema, none more, none
//! different). A schema changed without regenerating is red here.

use std::path::Path;

use fs_core_contract_regenerate::{check, read_config};

#[test]
fn regenerates_committed() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../fs-core-contract");
    let config = read_config(&root.join("capnp-gen.toml")).unwrap();
    let scratch =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("committed-{}", std::process::id()));
    let problems = check(&config, &root, &scratch).unwrap();
    assert!(problems.is_empty(), "{problems:?}");
    let _ = std::fs::remove_dir_all(&scratch);
}
