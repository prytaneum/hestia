use std::sync::{Mutex, PoisonError};

use proto::content::{
    ContentKind, ContentProject, ContentVersion, SearchQuery, SearchResult, VersionQuery,
};
use proto::provider::pack::{PackMember, PackRead, PackWritten, WriteQuery};
use wasmtime::component::{Component, Instance, InstancePre};
use wasmtime::Store;

use super::bindings::exports::hestia::content::{
    before_content_install, content_provider, on_content_changed, pack_provider,
};
use super::bindings::hestia::content::types as wit;
use super::events::ON_CONTENT_CHANGED;
use super::hook::BEFORE_CONTENT_INSTALL;
use super::records::{PackDecl, SourceDecl, UrlRef};
use crate::api::Chain;
use crate::runtime::extension::{Budget, Extension, Outcome};
use crate::runtime::{Loaded, Sandbox, SandboxError, State};

pub(crate) const CONTENT_PROVIDER: &str = "hestia:content/content-provider@0.1.0";
pub(crate) const PACK_PROVIDER: &str = "hestia:content/pack-provider@0.1.0";

pub enum ContentOp<'a> {
    Info,
    Search(&'a SearchQuery),
    Project(&'a str, Option<ContentKind>),
    Versions(&'a VersionQuery),
    ResolveUrl(&'a str),
}

pub enum Contented {
    Info(SourceDecl),
    Search(SearchResult),
    Project(ContentProject),
    Versions(Vec<ContentVersion>),
    Url(Option<UrlRef>),
}

struct ContentCall<'a> {
    op: ContentOp<'a>,
    answer: Mutex<Option<Contented>>,
}

impl Extension for ContentCall<'_> {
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
            let provider = content_provider::GuestIndices::new(pre)?.load(&mut *store, instance)?;
            let answer = match &self.op {
                ContentOp::Info => Ok(Contented::Info(
                    provider.call_info(&mut *store).await?.into(),
                )),
                ContentOp::Search(query) => provider
                    .call_search(&mut *store, &wit::SearchQuery::from((*query).clone()))
                    .await?
                    .map(|result| Contented::Search(result.into())),
                ContentOp::Project(project, kind) => provider
                    .call_project(&mut *store, project, kind.map(Into::into))
                    .await?
                    .map(|project| Contented::Project(project.into())),
                ContentOp::Versions(query) => provider
                    .call_versions(&mut *store, &wit::VersionQuery::from((*query).clone()))
                    .await?
                    .map(|versions| {
                        Contented::Versions(versions.into_iter().map(Into::into).collect())
                    }),
                ContentOp::ResolveUrl(url) => provider
                    .call_resolve_url(&mut *store, url)
                    .await?
                    .map(|found| Contented::Url(found.map(Into::into))),
            };
            Ok(answer.map(|answer| {
                *self.answer.lock().unwrap_or_else(PoisonError::into_inner) = Some(answer);
            }))
        })
    }
}

pub enum PackOp<'a> {
    Info,
    Claims(&'a [PackMember]),
    Read(&'a [PackMember]),
    Write(&'a WriteQuery),
}

pub enum Packed {
    Info(PackDecl),
    Claims(bool),
    Read(Box<PackRead>),
    Write(PackWritten),
}

struct PackCall<'a> {
    op: PackOp<'a>,
    answer: Mutex<Option<Packed>>,
}

fn members(members: &[PackMember]) -> Vec<pack_provider::Member> {
    members.iter().cloned().map(Into::into).collect()
}

impl Extension for PackCall<'_> {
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
            let provider = pack_provider::GuestIndices::new(pre)?.load(&mut *store, instance)?;
            let answer = match &self.op {
                PackOp::Info => Ok(Packed::Info(provider.call_info(&mut *store).await?.into())),
                PackOp::Claims(found) => Ok(Packed::Claims(
                    provider.call_claims(&mut *store, &members(found)).await?,
                )),
                PackOp::Read(found) => provider
                    .call_read(&mut *store, &members(found))
                    .await?
                    .and_then(|read| {
                        PackRead::try_from(read).map(|read| Packed::Read(Box::new(read)))
                    }),
                PackOp::Write(query) => provider
                    .call_write(&mut *store, &pack_provider::WriteQuery::from(*query))
                    .await?
                    .map(|written| Packed::Write(written.into())),
            };
            Ok(answer.map(|answer| {
                *self.answer.lock().unwrap_or_else(PoisonError::into_inner) = Some(answer);
            }))
        })
    }
}

pub(crate) fn check_exports(
    component: &Component,
    pre: &InstancePre<State>,
) -> Result<(), SandboxError> {
    let exported = |interface: &str| component.get_export_index(None, interface).is_some();
    if exported(CONTENT_PROVIDER) {
        content_provider::GuestIndices::new(pre).map_err(SandboxError::Load)?;
    }
    if exported(PACK_PROVIDER) {
        pack_provider::GuestIndices::new(pre).map_err(SandboxError::Load)?;
    }
    if exported(BEFORE_CONTENT_INSTALL) {
        before_content_install::GuestIndices::new(pre).map_err(SandboxError::Load)?;
    }
    if exported(ON_CONTENT_CHANGED) {
        on_content_changed::GuestIndices::new(pre).map_err(SandboxError::Load)?;
    }
    Ok(())
}

fn unanswered() -> SandboxError {
    SandboxError::Load(wasmtime::format_err!("the provider answered nothing"))
}

impl Sandbox {
    pub(crate) async fn content(
        &self,
        loaded: &Loaded,
        chain: Chain,
        op: ContentOp<'_>,
    ) -> Result<Contented, SandboxError> {
        let call = ContentCall {
            op,
            answer: Mutex::new(None),
        };
        self.extend(loaded, chain, &call).await?;
        call.answer
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner)
            .ok_or_else(unanswered)
    }

    pub(crate) async fn pack(
        &self,
        loaded: &Loaded,
        chain: Chain,
        op: PackOp<'_>,
    ) -> Result<Packed, SandboxError> {
        let call = PackCall {
            op,
            answer: Mutex::new(None),
        };
        self.extend(loaded, chain, &call).await?;
        call.answer
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner)
            .ok_or_else(unanswered)
    }
}
