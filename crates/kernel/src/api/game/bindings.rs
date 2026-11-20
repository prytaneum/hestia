wasmtime::component::bindgen!({
    path: ["../sdk/wit/kernel", "src/api/game/wit"],
    world: "hestia:game/full",
    imports: { default: async },
    exports: { default: async },
    with: { "hestia:kernel/types": crate::runtime::bindings::hestia::kernel::types },
});
