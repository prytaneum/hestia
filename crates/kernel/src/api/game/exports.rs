//! The two extension points of `hestia:game`: a plugin fills the flavor roster
//! or the Java roster by exporting `flavor-provider` or `java-provider`. Each
//! call runs the export in a fresh instance under the sandbox's bounds.

use std::sync::{Mutex, PoisonError};

use proto::java::JavaRelease;
use proto::minecraft::GameVersion;
use proto::profile::{InstanceProfile, ServerProfile};
use wasmtime::component::{Component, Instance, InstancePre};
use wasmtime::Store;

use super::bindings::exports::hestia::game::{flavor_provider, java_provider};
use super::bindings::hestia::game::types as wit;
use super::records::{Arch, FlavorDecl, JavaPackage, PlannedFile, Side};
use crate::api::Chain;
use crate::manifest::Os;
use crate::runtime::extension::{Budget, Extension, Outcome};
use crate::runtime::{Loaded, Sandbox, SandboxError, State};

pub const FLAVOR_PROVIDER: &str = "hestia:game/flavor-provider@0.1.0";
pub const JAVA_PROVIDER: &str = "hestia:game/java-provider@0.1.0";

/// What the host asks a flavor provider.
pub enum FlavorOp<'a> {
    Declare,
    Versions(&'a str),
    LoaderVersions(&'a str, &'a str),
    ResolveServer(&'a str, &'a str, Option<&'a str>),
    ResolveClient(&'a str, &'a str, Option<&'a str>),
    InstallPlan {
        flavor: &'a str,
        side: Side,
        version: &'a str,
        loader_version: Option<&'a str>,
        built: &'a [String],
    },
}

pub enum Flavored {
    Declared(Vec<FlavorDecl>),
    Versions(Vec<GameVersion>),
    Loaders(Vec<String>),
    Server(ServerProfile),
    Client(InstanceProfile),
    Plan(Vec<PlannedFile>),
}

struct FlavorCall<'a> {
    op: FlavorOp<'a>,
    answer: Mutex<Option<Flavored>>,
}

impl Extension for FlavorCall<'_> {
    fn budget(&self) -> Budget {
        Budget::Event
    }

    fn call<'a>(
        &'a self,
        store: &'a mut Store<State>,
        instance: &'a Instance,
        pre: &'a InstancePre<State>,
    ) -> Outcome<'a> {
        Box::pin(async move {
            let provider = flavor_provider::GuestIndices::new(pre)?.load(&mut *store, instance)?;
            let answer = match &self.op {
                FlavorOp::Declare => Ok(Flavored::Declared(
                    provider
                        .call_flavors(&mut *store)
                        .await?
                        .into_iter()
                        .map(Into::into)
                        .collect(),
                )),
                FlavorOp::Versions(flavor) => provider
                    .call_versions(&mut *store, flavor)
                    .await?
                    .map(|versions| {
                        Flavored::Versions(versions.into_iter().map(Into::into).collect())
                    }),
                FlavorOp::LoaderVersions(flavor, game) => provider
                    .call_loader_versions(&mut *store, flavor, game)
                    .await?
                    .map(Flavored::Loaders),
                FlavorOp::ResolveServer(flavor, version, loader) => provider
                    .call_resolve_server(&mut *store, flavor, version, *loader)
                    .await?
                    .map(|profile| Flavored::Server(profile.into())),
                FlavorOp::ResolveClient(flavor, version, loader) => provider
                    .call_resolve_client(&mut *store, flavor, version, *loader)
                    .await?
                    .map(|profile| Flavored::Client(profile.into())),
                FlavorOp::InstallPlan {
                    flavor,
                    side,
                    version,
                    loader_version,
                    built,
                } => provider
                    .call_install_plan(
                        &mut *store,
                        flavor,
                        wit::Side::from(*side),
                        version,
                        *loader_version,
                        built,
                    )
                    .await?
                    .map(|files| Flavored::Plan(files.into_iter().map(Into::into).collect())),
            };
            Ok(answer.map(|answer| {
                *self.answer.lock().unwrap_or_else(PoisonError::into_inner) = Some(answer);
            }))
        })
    }
}

/// What the host asks a Java provider.
pub enum JavaOp {
    Id,
    Releases,
    Resolve(i32, Os, Arch),
}

pub enum Javaed {
    Id(String),
    Releases(Vec<JavaRelease>),
    Package(JavaPackage),
}

struct JavaCall {
    op: JavaOp,
    answer: Mutex<Option<Javaed>>,
}

impl Extension for JavaCall {
    fn budget(&self) -> Budget {
        Budget::Event
    }

    fn call<'a>(
        &'a self,
        store: &'a mut Store<State>,
        instance: &'a Instance,
        pre: &'a InstancePre<State>,
    ) -> Outcome<'a> {
        Box::pin(async move {
            let provider = java_provider::GuestIndices::new(pre)?.load(&mut *store, instance)?;
            let answer = match &self.op {
                JavaOp::Id => Ok(Javaed::Id(provider.call_id(&mut *store).await?)),
                JavaOp::Releases => provider.call_releases(&mut *store).await?.map(|releases| {
                    Javaed::Releases(releases.into_iter().map(Into::into).collect())
                }),
                JavaOp::Resolve(major, os, arch) => provider
                    .call_resolve(
                        &mut *store,
                        *major,
                        wit::Os::from(*os),
                        wit::Arch::from(*arch),
                    )
                    .await?
                    .map(|package| Javaed::Package(package.into())),
            };
            Ok(answer.map(|answer| {
                *self.answer.lock().unwrap_or_else(PoisonError::into_inner) = Some(answer);
            }))
        })
    }
}

/// An export of the wrong type fails the load, not each call.
pub(crate) fn check_exports(
    component: &Component,
    pre: &InstancePre<State>,
) -> Result<(), SandboxError> {
    if component.get_export_index(None, FLAVOR_PROVIDER).is_some() {
        flavor_provider::GuestIndices::new(pre).map_err(SandboxError::Load)?;
    }
    if component.get_export_index(None, JAVA_PROVIDER).is_some() {
        java_provider::GuestIndices::new(pre).map_err(SandboxError::Load)?;
    }
    Ok(())
}

fn unanswered() -> SandboxError {
    SandboxError::Load(wasmtime::format_err!("the provider answered nothing"))
}

impl Sandbox {
    pub(crate) async fn flavor(
        &self,
        loaded: &Loaded,
        op: FlavorOp<'_>,
    ) -> Result<Flavored, SandboxError> {
        let call = FlavorCall {
            op,
            answer: Mutex::new(None),
        };
        self.extend(loaded, Chain::default(), &call).await?;
        call.answer
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner)
            .ok_or_else(unanswered)
    }

    pub(crate) async fn java(&self, loaded: &Loaded, op: JavaOp) -> Result<Javaed, SandboxError> {
        let call = JavaCall {
            op,
            answer: Mutex::new(None),
        };
        self.extend(loaded, Chain::default(), &call).await?;
        call.answer
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner)
            .ok_or_else(unanswered)
    }
}
