wasmtime::component::bindgen!({
    path: ["../sdk/wit/kernel", "src/api/instances/wit"],
    world: "hestia:instances/full",
    imports: { default: async },
    exports: { default: async },
    with: { "hestia:kernel/types": crate::runtime::bindings::hestia::kernel::types },
});
