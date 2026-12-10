//! End-to-end test: spawn the real `hestiad` binary on an isolated socket and
//! data directory, then drive it through the client SDK exactly as a front-end
//! would. This exercises the full stack — transport, router, services, the
//! process supervisor — against a running daemon.

mod catalogue;
mod daemon;
mod fixtures;
mod gating;
mod harness;
mod hooks;
mod instances;
mod plugins;
mod process;
mod ui;
