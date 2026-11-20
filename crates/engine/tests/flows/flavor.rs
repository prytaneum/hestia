//! A flavor a plugin registers lists beside the built-ins under its namespace,
//! resolves by its bare name while it is the only one, and leaves with its owner.

use std::sync::Arc;

use crate::fixture;
use engine::Side;
use proto::minecraft::Edition;

#[tokio::test]
async fn a_flavor_a_plugin_registers_resolves_by_its_bare_name_until_it_leaves() {
    let home = tempfile::tempdir().expect("temp home");
    let engine = fixture::engine(
        home.path(),
        vec![fixture::Flavor::resolving("base")],
        vec![],
    );
    let minecraft = engine.minecraft();
    minecraft
        .register("acme", Arc::new(fixture::Flavor::resolving("acme.loom")))
        .expect("namespaced");

    let ids: Vec<String> = minecraft
        .flavors(Side::Server, Edition::Java)
        .into_iter()
        .map(|flavor| flavor.id)
        .collect();
    assert_eq!(ids, ["base", "acme.loom"]);
    assert_eq!(
        minecraft
            .canonical(Side::Server, Edition::Java, "loom")
            .expect("the only plugin flavor of that name"),
        "acme.loom"
    );
    let profile = minecraft
        .resolve_server(Edition::Java, "loom", "1.21", None, home.path(), None)
        .await
        .expect("resolves");
    assert_eq!(profile.flavor, "acme.loom");
    assert!(minecraft
        .loader_versions(Side::Server, Edition::Java, "loom", "1.21")
        .await
        .expect("a flavor without loaders says so")
        .is_empty());

    assert_eq!(minecraft.unregister("acme"), 1);
    minecraft
        .canonical(Side::Server, Edition::Java, "loom")
        .expect_err("gone with its owner");
}
