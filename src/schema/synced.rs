//! What the caller keeps in step between their devices, for a page that shows it to them.

use async_graphql::{Context, Object, SimpleObject};

use crate::db::synced;
use crate::db::Db;
use crate::features::Feature;

use super::caller;

/// What follows an account from one device to the next, and how fresh it is.
#[derive(SimpleObject)]
pub struct Synced {
    /// Whichever spoke last first. Their names are in `activeNodes`.
    pub devices: Vec<SyncedDevice>,
    pub plays: SyncedKind,
    pub playlists: SyncedKind,
    /// Absent when no device has sent any.
    pub settings: Option<SyncedSettings>,
    /// Whether this server keeps backups at all.
    pub keeps_backups: bool,
}

#[derive(SimpleObject)]
pub struct SyncedKind {
    pub count: i64,
    /// When the last one came or changed. A play may be told to the hour only.
    pub at: Option<String>,
}

#[derive(SimpleObject)]
pub struct SyncedSettings {
    pub at: String,
    /// Whether the address of a music server is among them, sealed.
    pub has_server_url: bool,
}

#[derive(SimpleObject)]
pub struct SyncedDevice {
    pub device_id: String,
    /// How many songs it has said it holds.
    pub tracks: i64,
    pub last_backup_at: Option<String>,
    pub last_heard: Option<LastHeard>,
}

/// The last thing played on a device. `encryptedPayload` is as in `playbackHandoff`: when there is
/// one, the names beside it are placeholders.
#[derive(SimpleObject)]
pub struct LastHeard {
    pub track_title: String,
    pub artist_name: String,
    pub at: String,
    pub encrypted_payload: Option<String>,
}

impl From<synced::Kept> for SyncedKind {
    fn from(kept: synced::Kept) -> Self {
        SyncedKind {
            count: kept.count,
            at: kept.at,
        }
    }
}

impl From<synced::SyncedDevice> for SyncedDevice {
    fn from(device: synced::SyncedDevice) -> Self {
        SyncedDevice {
            device_id: device.device_id,
            tracks: device.tracks,
            last_backup_at: device.last_backup_at,
            last_heard: device.last_heard.map(|heard| LastHeard {
                track_title: heard.track_title,
                artist_name: heard.artist_name,
                at: heard.at,
                encrypted_payload: heard.encrypted_payload,
            }),
        }
    }
}

#[derive(Default)]
pub struct SyncedQuery;

#[Object]
impl SyncedQuery {
    /// What the caller keeps in step between their devices. Always their own: there is nobody to name.
    async fn synced(&self, ctx: &Context<'_>) -> async_graphql::Result<Synced> {
        let me = caller(ctx)?.username();
        let db = ctx.data::<Db>()?;
        Ok(Synced {
            devices: db.synced_devices(me)?.into_iter().map(Into::into).collect(),
            plays: db.synced_plays(me)?.into(),
            playlists: db.synced_playlists(me)?.into(),
            settings: db.get_synced_settings(me)?.map(|kept| SyncedSettings {
                at: kept.updated_at,
                has_server_url: kept.has_server_url,
            }),
            keeps_backups: Feature::CloudBackups.is_on(db),
        })
    }
}
