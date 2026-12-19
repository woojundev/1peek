//! Read-only access to a local KakaoTalk database copy.

mod account;
mod media;
mod model;
mod snapshot;
mod watermark;

pub use account::{
    Account, account_hashes, db_dir, db_name, device_uuid, find_user_id, secure_key, verify,
};
pub use model::{Media, Message, MsgKind, Room, RoomKind, SearchHit, System, SystemKind};
pub use snapshot::Snapshot;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("plist: {0}")]
    Plist(#[from] plist::Error),
    #[error("device uuid unavailable")]
    NoUuid,
    #[error("no logged-in account found")]
    NoAccount,
    #[error("user id not found")]
    UserIdNotFound,
    #[error("cancelled")]
    Cancelled,
    #[error("database file not found")]
    DbNotFound,
    #[error("database key rejected")]
    WrongKey,
    #[error("database kept changing while copying")]
    Busy,
    #[error("unsupported platform")]
    Unsupported,
}

pub type Result<T, E = Error> = std::result::Result<T, E>;
