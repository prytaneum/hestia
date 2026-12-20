use minecraft::content::{Content, ContentKind};
use minecraft::instance::Instances;
use tauri::{AppHandle, Manager};
use uuid::Uuid;

pub fn share(app: &AppHandle, instance_id: Uuid, kind: ContentKind) {
    if kind != ContentKind::ResourcePack {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        app.state::<Instances>()
            .sync_packs(instance_id, &app.state::<Content>(), None)
            .await;
    });
}
