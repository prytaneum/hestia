//! `plugin.ui.*`: what a plugin's frame asks of the daemon.

use std::sync::Arc;

use client::transport::protocol::Event;
use host::{UiFailure, UiSubscription};
use proto::error::ErrorInfo;
use proto::plugin::{
    PluginUiCall, PluginUiConsole, PluginUiEvent, PluginUiFetch, PluginUiPackages,
    PluginUiPackagesResult, PluginUiReply, PluginUiRequest, PluginUiSubscribe, PluginUiUnsubscribe,
};
use proto::{Empty, Topic};
use serde_json::Value;

use super::plugin::checked_locale;
use crate::router::{Channels, ServiceResult};
use crate::runtime::Runtime;

/// A plugin's own refusal is the answer; only a failure of the request itself is an error.
fn reply(outcome: Result<Value, UiFailure>) -> ServiceResult<PluginUiReply> {
    match outcome {
        Ok(value) => Ok(PluginUiReply { value, error: None }),
        Err(UiFailure::Refused(fault)) => Ok(PluginUiReply {
            value: Value::Null,
            error: Some(fault),
        }),
        Err(UiFailure::Plugin(error)) => Err(ErrorInfo::from(error)),
    }
}

fn forward(
    runtime: Arc<Runtime>,
    owner: u64,
    plugin: String,
    interface: String,
    sub: UiSubscription,
) {
    tokio::spawn(async move {
        let UiSubscription { id, mut events } = sub;
        while let Some(event) = events.recv().await {
            let pushed = PluginUiEvent {
                subscription: id.to_string(),
                plugin: plugin.clone(),
                interface: interface.clone(),
                event,
            };
            let Ok(payload) = serde_json::to_value(pushed) else {
                continue;
            };
            let event = Event {
                topic: PluginUiEvent::TOPIC.to_owned(),
                payload,
            };
            if !runtime.hub().send_to(owner, &event) {
                runtime.plugins().ui_unsubscribe(owner, id);
                break;
            }
        }
    });
}

pub(super) fn register(on: &mut Channels<'_>) {
    on.handle::<PluginUiPackages, _, _>(|_: Empty, ctx| async move {
        Ok(PluginUiPackagesResult {
            packages: ctx.runtime.plugins().ui_packages(),
        })
    });

    on.handle::<PluginUiCall, _, _>(|p, ctx| async move {
        reply(
            ctx.runtime
                .plugins()
                .ui_call(&p.plugin, &p.interface, &p.function, p.args)
                .await,
        )
    });

    on.handle::<PluginUiSubscribe, _, _>(|p, ctx| async move {
        let plugins = ctx.runtime.plugins();
        let subscribed = plugins.ui_subscribe(ctx.conn_id, &p.plugin, &p.interface);
        // The connection's teardown unlinks it before it drops its subscriptions, so a link
        // that is gone here means the drop may already have run.
        if let Ok(sub) = &subscribed {
            if !ctx.runtime.hub().is_attached(ctx.conn_id) {
                plugins.ui_unsubscribe(ctx.conn_id, sub.id);
            }
        }
        reply(subscribed.map(|sub| {
            let id = Value::String(sub.id.to_string());
            forward(ctx.runtime.clone(), ctx.conn_id, p.plugin, p.interface, sub);
            id
        }))
    });

    on.handle::<PluginUiUnsubscribe, _, _>(|p, ctx| async move {
        if let Ok(id) = p.id.parse() {
            ctx.runtime.plugins().ui_unsubscribe(ctx.conn_id, id);
        }
        Ok(Empty {})
    });

    on.handle::<PluginUiFetch, _, _>(|p, ctx| async move {
        reply(ctx.runtime.plugins().ui_fetch(p).await)
    });

    on.handle::<PluginUiConsole, _, _>(|p, ctx| async move {
        ctx.runtime
            .plugins()
            .ui_console(&p.plugin, p.level, &p.text);
        Ok(Empty {})
    });

    on.handle::<PluginUiRequest, _, _>(|p, ctx| async move {
        checked_locale(p.locale.as_deref())?;
        reply(
            ctx.runtime
                .plugins()
                .ui_request(&p.plugin, p.locale, p.entry, &p.name, &p.args)
                .await
                .map(Value::String),
        )
    });
}
