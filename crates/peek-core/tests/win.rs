//! Exercises the Windows pipeline (key store → per-file keys → merged snapshot) on synthetic files.

use std::path::{Path, PathBuf};

use aes::Aes256;
use aes::cipher::{Array, BlockCipherEncrypt, KeyInit};
use hmac::{Hmac, Mac};
use peek_core::{MsgKind, RoomKind, Snapshot, WinAccount, device_key, verify_win};
use rusqlite::Connection;
use sha2::Sha256;

const RECIPE: [u8; 32] = [7; 32];
const SALT: [u8; 32] = [9; 32];
const IKM: [u8; 32] = [5; 32];

fn hmac256(key: &[u8], parts: &[&[u8]]) -> [u8; 32] {
    let mut m = Hmac::<Sha256>::new_from_slice(key).unwrap();
    for p in parts {
        m.update(p);
    }
    m.finalize().into_bytes().into()
}

/// RFC 3394 wrap.
fn wrap(kek: &[u8; 32], key: &[u8]) -> Vec<u8> {
    let aes = Aes256::new_from_slice(kek).unwrap();
    let n = key.len() / 8;
    let mut a = 0xA6A6_A6A6_A6A6_A6A6u64;
    let mut r: Vec<[u8; 8]> = key.chunks(8).map(|c| c.try_into().unwrap()).collect();
    for j in 0..6 {
        for i in 1..=n {
            let mut b = [0u8; 16];
            b[..8].copy_from_slice(&a.to_be_bytes());
            b[8..].copy_from_slice(&r[i - 1]);
            let mut block = Array::from(b);
            aes.encrypt_block(&mut block);
            a = u64::from_be_bytes(block[..8].try_into().unwrap()) ^ (n * j + i) as u64;
            r[i - 1].copy_from_slice(&block[8..]);
        }
    }
    let mut out = a.to_be_bytes().to_vec();
    out.extend(r.concat());
    out
}

fn cbor_head(major: u8, n: usize, out: &mut Vec<u8>) {
    match n {
        0..24 => out.push(major << 5 | n as u8),
        24..256 => out.extend([major << 5 | 24, n as u8]),
        _ => {
            out.push(major << 5 | 25);
            out.extend((n as u16).to_be_bytes());
        }
    }
}
fn cbor_text(s: &str, out: &mut Vec<u8>) {
    cbor_head(3, s.len(), out);
    out.extend(s.as_bytes());
}
/// Byte strings are arrays of integers, as KakaoTalk writes them.
fn cbor_bytes(b: &[u8], out: &mut Vec<u8>) {
    cbor_head(4, b.len(), out);
    for &x in b {
        cbor_head(0, x as usize, out);
    }
}

fn file_key(rel: &str) -> [u8; 32] {
    hmac256(b"test", &[rel.as_bytes()])
}

struct Fixture {
    root: PathBuf,
    acc: WinAccount,
    tmp: PathBuf,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn fixture(name: &str, chats: &[i64]) -> Fixture {
    let root = std::env::temp_dir().join(format!("peek-win-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let dir = root.join("users").join("a".repeat(40));
    let tmp = root.join("tmp");
    std::fs::create_dir_all(dir.join("chat_data")).unwrap();
    std::fs::create_dir_all(&tmp).unwrap();
    let device = device_key("uuid", "model", "serial");
    let kek = hmac256(&RECIPE, &[device.as_bytes(), b"ikm-wrap"]);
    std::fs::write(dir.join("profile.dat"), wrap(&kek, &IKM)).unwrap();

    let bound = hmac256(&RECIPE, &[&IKM, b"entropy-bound-kek"]);
    let prk = hmac256(&SALT, &[&bound]);
    let mut rels = vec![
        "chat_data\\chatListInfo.edb".to_owned(),
        "talkUser.edb".to_owned(),
        "chat_data\\openLinkListInfo.edb".to_owned(),
    ];
    rels.extend(chats.iter().map(|c| format!("chat_data\\chatLogs_{c}.edb")));
    let mut st = Vec::new();
    cbor_head(5, 3, &mut st);
    cbor_text("info_prefix", &mut st);
    cbor_bytes(b"v2:", &mut st);
    cbor_text("salt", &mut st);
    cbor_bytes(&SALT, &mut st);
    cbor_text("wrapped_dek_map", &mut st);
    cbor_head(4, rels.len(), &mut st);
    for rel in &rels {
        let k = hmac256(&prk, &[b"v2:", rel.as_bytes(), &[1]]);
        cbor_head(4, 2, &mut st);
        cbor_bytes(rel.as_bytes(), &mut st);
        cbor_bytes(&wrap(&k, &file_key(rel)), &mut st);
    }
    std::fs::write(dir.join("appstate.dat"), st).unwrap();

    Fixture {
        root,
        acc: WinAccount {
            dir,
            recipe: RECIPE,
            device,
        },
        tmp,
    }
}

fn db(f: &Fixture, rel: &str, sql: &str) -> Connection {
    let p: PathBuf = rel.split('\\').fold(f.acc.dir.clone(), |p, c| p.join(c));
    let c = Connection::open(&p).unwrap();
    let hex: String = file_key(rel).iter().map(|b| format!("{b:02x}")).collect();
    c.pragma_update(None, "key", format!("x'{hex}'")).unwrap();
    c.execute_batch("PRAGMA journal_mode = wal; PRAGMA wal_autocheckpoint = 0;")
        .unwrap();
    c.execute_batch(sql).unwrap();
    c
}

const CHAT_LOGS: &str = "CREATE TABLE chatLogs (logId INTEGER PRIMARY KEY, authorId INTEGER, type INTEGER,
  sendAt INTEGER, message TEXT, attachment TEXT, deleted INTEGER, is_encrypt_delete_msg INTEGER,
  revision INTEGER DEFAULT 0);
  CREATE TABLE chatlogHistory (logId INTEGER NOT NULL, revision INTEGER NOT NULL, authorId INTEGER NOT NULL,
    type INTEGER NOT NULL, message TEXT, attachment TEXT, referer INTEGER, PRIMARY KEY (logId, revision));";

/// Rooms 1 (1:1 with 200), 2 (group), 3 (open 1:1 on my link 900 with 400), 5 (memo).
fn base(f: &Fixture) -> Vec<Connection> {
    let list = db(
        f,
        "chat_data\\chatListInfo.edb",
        "CREATE TABLE chatRoomList (chatId INTEGER, type TEXT, linkId INTEGER, chatRoomTitle TEXT,
           newMessageCount INTEGER, activeMembersCount INTEGER, directChatMemberId INTEGER,
           titleDisplayMembers TEXT, lastUpdatedAt INTEGER, chatRoomImageUrl TEXT);
         CREATE TABLE chatMembers (chatId INTEGER, userId INTEGER, isActive INTEGER, watermark INTEGER);
         INSERT INTO chatRoomList VALUES (1, 'DirectChat', NULL, '', 1, 2, 200, '200', 0, ''),
           (2, 'MultiChat', NULL, '', 0, 3, 0, '200,300', 0, ''),
           (3, 'OD', 900, '', 0, 2, 400, '400', 0, ''),
           (5, 'MemoChat', NULL, '', 0, 1, 0, '100', 0, '');
         INSERT INTO chatMembers VALUES (1, 100, 1, 12), (1, 200, 1, 11), (2, 100, 1, 20), (2, 200, 1, 20),
           (2, 300, 1, 0), (3, 100, 1, 30), (3, 400, 1, 30), (5, 100, 1, 50);",
    );
    let users = db(
        f,
        "talkUser.edb",
        "CREATE TABLE Profiles (userId INTEGER, linkId INTEGER, nickname TEXT, imageUrl TEXT);
         INSERT INTO Profiles VALUES (100, 0, 'Me', ''), (200, 0, 'Friendo', 'https://x/f.jpg'),
           (300, 0, 'Third', ''), (400, 900, 'OpenAlias', 'https://x/o.jpg'), (100, 900, 'MyOpen', '');",
    );
    let links = db(
        f,
        "chat_data\\openLinkListInfo.edb",
        "CREATE TABLE openLinkList (linkId INTEGER, hostUserId INTEGER, linkName TEXT, linkImageUrl TEXT);
         INSERT INTO openLinkList VALUES (900, 100, 'My Link', '');",
    );
    let mut out = vec![list, users, links];
    for (chat, rows) in [
        (2, "(20, 200, 1, 1000, 'group hi', '{}', 0, 0, 0)"),
        (3, "(30, 400, 1, 1000, 'open hi', '{}', 0, 0, 0)"),
        (5, "(50, 100, 1, 1000, 'note', '{}', 0, 0, 0)"),
    ] {
        out.push(db(
            f,
            &format!("chat_data\\chatLogs_{chat}.edb"),
            &format!("{CHAT_LOGS} INSERT INTO chatLogs VALUES {rows};"),
        ));
    }
    out
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
}

fn snap(f: &Fixture) -> Snapshot {
    snap_keep(f, &f.root.join("originals"))
}

fn snap_keep(f: &Fixture, keep: &Path) -> Snapshot {
    let dir = f
        .tmp
        .join(format!("{}", now() as u128 * 1000 + rand_u16() as u128));
    std::fs::create_dir_all(&dir).unwrap();
    let s = Snapshot::open_win(&f.acc, &dir, keep).unwrap();
    // Copies are deleted right after loading.
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
    s
}

fn rand_u16() -> u16 {
    use std::sync::atomic::{AtomicU16, Ordering};
    static N: AtomicU16 = AtomicU16::new(0);
    N.fetch_add(1, Ordering::Relaxed)
}

#[test]
fn rooms_messages_and_deleted_originals() {
    let f = fixture("main", &[1, 2, 3, 5]);
    let _keep = base(&f);
    let t = now();
    let chat = db(&f, "chat_data\\chatLogs_1.edb", CHAT_LOGS);
    chat.execute_batch(&format!(
        "INSERT INTO chatLogs VALUES (10, 200, 1, {t}, 'hi', '{{}}', 0, 0, 0), (11, 100, 1, {t}, 'yo', '{{}}', 0, 0, 0),
           (12, 200, 1, {t}, 'secret', '{{}}', 0, 0, 0);"
    ))
    .unwrap();
    // Deleted for everyone later: KakaoTalk overwrites the row with ciphertext.
    chat.execute_batch(
        "UPDATE chatLogs SET type = 16385, message = 'CIPHER', attachment = '{\"enc\":\"x\"}',
           is_encrypt_delete_msg = 1 WHERE logId = 12;",
    )
    .unwrap();
    chat.execute(
        "INSERT INTO chatLogs VALUES (13, 200, 1, ?1, 'new', '{}', 0, 0, 0),
           (14, 200, 16385, ?1, 'CIPHER2', '{\"enc\":\"y\"}', 0, 1, 0)",
        [t],
    )
    .unwrap();

    verify_win(&f.acc).unwrap();
    let s = snap(&f);
    let rooms = s.rooms().unwrap();
    let title = |id: i64| rooms.iter().find(|r| r.chat_id == id).unwrap();
    assert_eq!(rooms.len(), 4);
    assert_eq!(
        (title(1).kind, title(1).title.as_str(), title(1).unread),
        (RoomKind::Direct, "Friendo", 1)
    );
    assert_eq!(title(1).avatars, ["https://x/f.jpg"]);
    assert_eq!(
        (title(2).kind, title(2).title.as_str()),
        (RoomKind::Group, "Friendo, Third")
    );
    assert_eq!(
        (title(3).kind, title(3).title.as_str()),
        (RoomKind::Open, "OpenAlias")
    );
    assert_eq!(
        (title(5).kind, title(5).title.as_str()),
        (RoomKind::Memo, "Me")
    );

    let m = s.messages(1, None, 50).unwrap();
    let by = |id: i64| m.iter().find(|x| x.log_id == id).unwrap();
    assert_eq!(m.len(), 5);
    assert!(by(11).mine && !by(10).mine);
    assert_eq!(
        (by(12).text.as_str(), by(12).deleted, by(12).kind),
        ("secret", true, MsgKind::Text)
    );
    // Never seen in plain text: no ciphertext shown.
    assert_eq!((by(14).text.as_str(), by(14).deleted), ("", true));
    assert!(by(13).unread_by_me && !by(12).unread_by_me);
    // Friend read up to 11: my 11 is read, my position 12.
    assert_eq!(by(11).unread, Some(0));
    assert_eq!(s.deleted(10).unwrap().len(), 2);
    // Like the Mac app, the original of a deleted message is searchable.
    assert_eq!(s.search("secr", 10).unwrap().len(), 1);
    assert_eq!(s.search("new", 10).unwrap().len(), 1);
}

#[test]
fn original_kept_after_wal_is_gone() {
    let f = fixture("seen", &[1, 2, 3, 5]);
    let _keep = base(&f);
    let t = now();
    let chat = db(&f, "chat_data\\chatLogs_1.edb", CHAT_LOGS);
    chat.execute(
        "INSERT INTO chatLogs VALUES (70, 200, 1, ?1, 'before', '{}', 0, 0, 0)",
        [t],
    )
    .unwrap();
    let first = snap(&f);
    assert_eq!(first.messages(1, None, 10).unwrap()[0].text, "before");
    chat.execute_batch(
        "UPDATE chatLogs SET type = 16385, message = 'CIPHER', is_encrypt_delete_msg = 1 WHERE logId = 70;
         PRAGMA wal_checkpoint(TRUNCATE);",
    )
    .unwrap();
    assert!(
        std::fs::metadata(wal(&f.acc.dir, 1))
            .map(|m| m.len())
            .unwrap_or(0)
            == 0
    );
    let m = snap(&f).messages(1, None, 10).unwrap();
    assert_eq!((m[0].text.as_str(), m[0].deleted), ("before", true));
}

#[test]
fn original_kept_across_restarts() {
    let f = fixture("restart", &[1, 2, 3, 5]);
    let _keep = base(&f);
    let t = now();
    let chat = db(&f, "chat_data\\chatLogs_1.edb", CHAT_LOGS);
    chat.execute(
        "INSERT INTO chatLogs VALUES (80, 200, 1, ?1, 'persisted', '{}', 0, 0, 0)",
        [t],
    )
    .unwrap();
    let a = f.root.join("originals");
    drop(snap_keep(&f, &a));
    // A fresh run: another path loads only what the file holds.
    let b = f.root.join("restarted");
    std::fs::copy(&a, &b).unwrap();
    let bytes = std::fs::read(&b).unwrap();
    assert!(!bytes.windows(9).any(|w| w == b"persisted"));
    chat.execute_batch(
        "UPDATE chatLogs SET type = 16385, message = 'CIPHER', is_encrypt_delete_msg = 1 WHERE logId = 80;
         PRAGMA wal_checkpoint(TRUNCATE);",
    )
    .unwrap();
    let m = snap_keep(&f, &b).messages(1, None, 10).unwrap();
    assert_eq!((m[0].text.as_str(), m[0].deleted), ("persisted", true));
}

#[test]
fn deleted_original_outlives_the_keep_window() {
    let f = fixture("outlive", &[1, 2, 3, 5]);
    let _keep = base(&f);
    // Sent just inside the 7-day window, which closes 2 seconds later.
    let t = now() - 7 * 86400 + 2;
    let chat = db(&f, "chat_data\\chatLogs_1.edb", CHAT_LOGS);
    chat.execute(
        "INSERT INTO chatLogs VALUES (81, 200, 1, ?1, 'old but deleted', '{}', 0, 0, 0)",
        [t],
    )
    .unwrap();
    let a = f.root.join("originals");
    drop(snap_keep(&f, &a));
    chat.execute_batch(
        "UPDATE chatLogs SET type = 16385, message = 'CIPHER', is_encrypt_delete_msg = 1 WHERE logId = 81;
         PRAGMA wal_checkpoint(TRUNCATE);",
    )
    .unwrap();
    assert_eq!(snap_keep(&f, &a).messages(1, None, 10).unwrap()[0].text, "old but deleted");
    std::thread::sleep(std::time::Duration::from_secs(3));
    let b = f.root.join("later");
    std::fs::copy(&a, &b).unwrap();
    // The first snapshot after the window closes drops old originals; the next one must still show it.
    drop(snap_keep(&f, &b));
    let m = snap_keep(&f, &b).messages(1, None, 10).unwrap();
    assert_eq!((m[0].text.as_str(), m[0].deleted), ("old but deleted", true));
}

#[test]
fn edited_messages_keep_original_from_history() {
    let f = fixture("edits", &[1, 2, 3, 5]);
    let _keep = base(&f);
    let t = now();
    let chat = db(&f, "chat_data\\chatLogs_1.edb", CHAT_LOGS);
    chat.execute_batch(&format!(
        "INSERT INTO chatLogs VALUES (90, 200, 1, {t}, 'after', '{{}}', 0, 0, 1),
           (91, 200, 1, {t}, 'no history', '{{}}', 0, 0, 1),
           (92, 200, 1, {t}, 'latest', '{{}}', 0, 0, 2),
           (93, 200, 1, {t}, 'plain', '{{}}', 0, 0, 0);
         INSERT INTO chatlogHistory VALUES (90, 0, 200, 1, 'before', '{{}}', 0),
           (90, 1, 200, 1, 'after', '{{}}', 0),
           (92, 0, 200, 1, 'original', '{{}}', 0),
           (92, 1, 200, 1, 'middle', '{{}}', 0),
           (92, 2, 200, 1, 'latest', '{{}}', 0);"
    ))
    .unwrap();
    let s = snap(&f);
    let m = s.messages(1, None, 50).unwrap();
    let by = |id: i64| m.iter().find(|x| x.log_id == id).unwrap();
    assert_eq!(
        (by(90).text.as_str(), by(90).edited, by(90).original.as_deref()),
        ("after", true, Some("before"))
    );
    assert_eq!((by(91).text.as_str(), by(91).edited), ("no history", true));
    assert_eq!(by(91).original, None);
    assert_eq!(
        (by(92).text.as_str(), by(92).edited, by(92).original.as_deref()),
        ("latest", true, Some("original"))
    );
    assert!(!by(93).edited && by(93).original.is_none());
}

fn wal(dir: &Path, chat: i64) -> PathBuf {
    dir.join(format!("chat_data/chatLogs_{chat}.edb-wal"))
}

#[test]
fn wrong_recipe_is_rejected() {
    let mut f = fixture("wrong", &[]);
    f.acc.recipe[0] ^= 1;
    assert!(verify_win(&f.acc).is_err());
    assert!(Snapshot::open_win(&f.acc, &f.tmp, &f.root.join("originals")).is_err());
}
