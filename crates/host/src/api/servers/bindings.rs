wasmtime::component::bindgen!({
    path: ["../sdk/wit/kernel", "src/api/servers/wit"],
    world: "hestia:servers/full",
    imports: { default: async },
    exports: { default: async },
    additional_derives: [serde::Serialize, serde::Deserialize],
    with: { "hestia:kernel/types": crate::runtime::bindings::hestia::kernel::types },
});
