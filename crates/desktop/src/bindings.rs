use api::content::ImportedContent;
use api::events::{InstallPlannedEvent, InstallProgressEvent, ServerChangedEvent, StatusEvent};
use api::packs::CreateFromPackFile;
use api::servers::{ConsoleRequest, ImportServer};
use api::stats::Stats;
use client::{LocalBinary, LocalStatus};
use common::pagination::Paginated;
use minecraft::auth::Account;
use minecraft::content::{
    Category, ContentFile, Folder, Imported, InstallReport, InstallRequest, Project,
    ProjectDetails, ProviderInfo, SearchQuery, Update, World,
};
use minecraft::instance::{
    Candidate, ExportFormat, ExportRequest, ExportTree, ImportSource, Instance, InstanceSync,
    InstanceUpdate, LaunchOptions, Modpack, NewInstance, QuickPlaySupport, RecentPlay, RunsOn,
    Screenshot, SharedOption, SyncStatus,
};
use minecraft::java::{Runtime, Update as JavaUpdate};
use minecraft::loader::{GameVersion, LoaderInfo, LoaderVersion};
use minecraft::multiplayer::{NewServer, SavedServer};
use minecraft::profiles::{PlayerLook, PlayerProfile};
use minecraft::skins::{TextureFile, Wardrobe};
use ts_rs::TypeVisitor;

use crate::daemon::{Link, Remote, Sourced};
use crate::instance::{
    ExportedEvent, InstanceStatus, LogEvent, PackLinkFailedEvent,
    StatusEvent as InstanceStatusEvent, UsageEvent,
};
use crate::multiplayer::JoinedEvent;
use crate::presence::PresenceInfo;
use crate::server::{ConsoleUpdate, InspectedServer, PackInfo};
use crate::storage::{MoveStatus, StorageInfo};
use crate::{content, java};

pub fn daemon(types: &mut impl TypeVisitor) {
    types.visit::<Remote>();
    types.visit::<Link>();
    types.visit::<LocalStatus>();
    types.visit::<LocalBinary>();
    types.visit::<Sourced<StatusEvent>>();
    types.visit::<InstallPlannedEvent>();
    types.visit::<InstallProgressEvent>();
    types.visit::<ServerChangedEvent>();
    types.visit::<ImportedContent>();
    types.visit::<PackInfo>();
    types.visit::<InspectedServer>();
    types.visit::<ImportServer>();
    types.visit::<CreateFromPackFile>();
    types.visit::<ConsoleUpdate>();
    types.visit::<ConsoleRequest>();
    types.visit::<Stats>();
}

pub fn desktop(types: &mut impl TypeVisitor) {
    types.visit::<Account>();
    types.visit::<StorageInfo>();
    types.visit::<MoveStatus>();
    types.visit::<Runtime>();
    types.visit::<JavaUpdate>();
    types.visit::<java::InstallStatus>();
    types.visit::<java::InstallEvent>();
    types.visit::<GameVersion>();
    types.visit::<LoaderInfo>();
    types.visit::<LoaderVersion>();
    types.visit::<Instance>();
    types.visit::<NewInstance>();
    types.visit::<InstanceUpdate>();
    types.visit::<LaunchOptions>();
    types.visit::<QuickPlaySupport>();
    types.visit::<RecentPlay>();
    types.visit::<InstanceStatus>();
    types.visit::<InstanceStatusEvent>();
    types.visit::<LogEvent>();
    types.visit::<UsageEvent>();
    types.visit::<Modpack>();
    types.visit::<PackLinkFailedEvent>();
    types.visit::<ImportSource>();
    types.visit::<Candidate>();
    types.visit::<RunsOn>();
    types.visit::<ExportFormat>();
    types.visit::<ExportTree>();
    types.visit::<ExportRequest>();
    types.visit::<ExportedEvent>();
    types.visit::<Screenshot>();
    types.visit::<SyncStatus>();
    types.visit::<InstanceSync>();
    types.visit::<SharedOption>();
    types.visit::<ProviderInfo>();
    types.visit::<SearchQuery>();
    types.visit::<Paginated<Project>>();
    types.visit::<Category>();
    types.visit::<ProjectDetails>();
    types.visit::<ContentFile>();
    types.visit::<Folder>();
    types.visit::<InstallRequest>();
    types.visit::<InstallReport>();
    types.visit::<Imported>();
    types.visit::<Update>();
    types.visit::<World>();
    types.visit::<content::InstallPlannedEvent>();
    types.visit::<content::InstallProgressEvent>();
    types.visit::<SavedServer>();
    types.visit::<NewServer>();
    types.visit::<JoinedEvent>();
    types.visit::<PresenceInfo>();
    types.visit::<Wardrobe>();
    types.visit::<PlayerProfile>();
    types.visit::<PlayerLook>();
    types.visit::<TextureFile>();
}
