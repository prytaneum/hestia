//! Cargo does not track `option_env!`: without this a warm cache would ship a build stamped
//! with the wrong channel.
fn main() {
    println!("cargo:rerun-if-env-changed=HESTIA_CHANNEL");
}
