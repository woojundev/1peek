//! Exercises `Snapshot` against a small synthetic SQLCipher database.

use std::path::{Path, PathBuf};

use peek_core::{
    Account, Error, MsgKind, RoomKind, Snapshot, System, SystemKind, db_dir, db_name, secure_key,
    verify,
};
use rusqlite::{Connection, params};

const ME: i64 = 111_111_111;
const UUID: &str = "0A1B2C3D-4E5F-6071-8293-A4B5C6D7E8F9";

fn acc() -> Account {
    Account {
        user_id: ME as u64,
        uuid: UUID.into(),
    }
}

fn members(ids: &[i64]) -> Vec<u8> {
    let mut out = Vec::new();
    plist::to_writer_binary(&mut out, &ids.to_vec()).unwrap();
    out
}

struct Fixture {
    root: PathBuf,
    data: PathBuf,
    tmp: PathBuf,
    writer: Connection,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn open_writer(path: &Path, acc: &Account) -> Connection {
    let c = Connection::open(path).unwrap();
    c.execute_batch("PRAGMA cipher_default_compatibility = 3;")
        .unwrap();
    c.pragma_update(None, "key", secure_key(acc.user_id, &acc.uuid))
        .unwrap();
    c
}

/// Builds the database in WAL mode and keeps the writer open so recent rows stay in `-wal`.
fn fixture(name: &str) -> Fixture {
    let root = std::env::temp_dir().join(format!("peek-test-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let data = root.join("Data");
    let tmp = root.join("tmp");
    std::fs::create_dir_all(db_dir(&data)).unwrap();
    std::fs::create_dir_all(&tmp).unwrap();
    let c = open_writer(&db_dir(&data).join(db_name(ME as u64, UUID)), &acc());
    c.execute_batch(
        "PRAGMA journal_mode = wal; PRAGMA wal_autocheckpoint = 0;
         CREATE TABLE NTChatRoom (chatId INTEGER NOT NULL DEFAULT 0, linkId INTEGER NOT NULL DEFAULT 0,
           type INTEGER NOT NULL DEFAULT 0, chatName TEXT, imageUrl TEXT, hidden BOOL NOT NULL DEFAULT 0,
           lastUpdatedAt INTEGER, lastLogId INTEGER NOT NULL DEFAULT 0, lastSeenLogId INTEGER NOT NULL DEFAULT 0,
           countOfNewMessage INTEGER NOT NULL DEFAULT 0, activeMembersCount INTEGER NOT NULL DEFAULT 0,
           displayMemberIds BLOB, directChatMemberUserId INTEGER NOT NULL DEFAULT 0, watermarkKeys BLOB,
           watermarkValues BLOB, PRIMARY KEY (chatId, linkId));
         CREATE TABLE NTUser (userId INTEGER NOT NULL DEFAULT 0, linkId INTEGER NOT NULL DEFAULT 0,
           friendNickName TEXT, nickName TEXT, displayName TEXT, profileImageUrl TEXT, PRIMARY KEY (userId, linkId));
         CREATE TABLE NTOpenLink (linkId INTEGER PRIMARY KEY, userId INTEGER NOT NULL DEFAULT 0, linkName TEXT,
           linkImageUrl TEXT);
         CREATE TABLE NTChatMessage (chatId INTEGER NOT NULL DEFAULT 0, logId INTEGER NOT NULL DEFAULT 0,
           msgId INTEGER NOT NULL DEFAULT 0, authorId INTEGER NOT NULL DEFAULT 0, type INTEGER NOT NULL DEFAULT -1,
           attachment TEXT, message TEXT, sentAt INTEGER DEFAULT 0, revision INTEGER NOT NULL DEFAULT 0, extra TEXT,
           PRIMARY KEY (chatId, logId, msgId));
         INSERT INTO NTUser VALUES (111111111, 0, NULL, 'Me', NULL, ''),
           (222, 0, 'Friendo', 'F', NULL, 'https://x/f.jpg'), (333, 0, '', 'Third', NULL, NULL),
           (222, 900, NULL, 'OpenAlias', NULL, 'https://x/o.jpg'), (111111111, 900, NULL, 'MyOpen', NULL, NULL),
           (444, 901, NULL, 'Stranger', NULL, 'https://x/s.jpg'), (777, 0, NULL, 'Shop', NULL, 'https://x/shop.jpg');
         INSERT INTO NTOpenLink VALUES (900, 555, 'Fun Club', 'https://x/club.jpg'), (901, 111111111, 'My Link', '');",
    )
    .unwrap();
    let room = "INSERT INTO NTChatRoom (chatId, linkId, type, chatName, hidden, lastUpdatedAt, lastSeenLogId,
        countOfNewMessage, activeMembersCount, displayMemberIds, directChatMemberUserId) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)";
    for p in [
        params![1, 0, 0, "", 0, 1000, 101, 2, 2, members(&[222]), 222],
        params![2, 0, 1, "", 0, 900, 0, 0, 3, members(&[222, 333]), 0],
        params![3, 0, 2, "", 0, 5000, 0, 1, 2, members(&[777]), 777],
        params![4, 900, 4, "", 0, 800, 401, 0, 40, None::<Vec<u8>>, 0],
        params![5, 901, 3, "", 0, 0, 0, 0, 2, members(&[444]), 0],
        params![6, 0, 5, "", 0, 100, 0, 0, 1, members(&[]), 0],
        params![7, 0, 0, "", 1, 9000, 0, 1, 2, members(&[222]), 222],
        params![8, 0, 9999, "", 0, 9000, 0, 0, 0, None::<Vec<u8>>, 0],
    ] {
        c.execute(room, p).unwrap();
    }
    let msg = "INSERT INTO NTChatMessage (chatId, logId, authorId, type, message, attachment, sentAt) VALUES (?1,?2,?3,?4,?5,?6,?7)";
    for p in [
        params![1, 100, ME, 1, "hello there", None::<String>, 1001],
        params![
            1,
            101,
            222,
            1,
            "hi 100% sure",
            Some(r#"{"silence":true}"#),
            1002
        ],
        params![
            1,
            102,
            222,
            2,
            "",
            Some(
                r#"{"url":"https://c/f?expires=1500","thumbnailUrl":"https://c/t?expires=1500","w":4,"h":3,"expire":9000000}"#
            ),
            1003
        ],
        params![1, 103, 222, 16385, "secret\noops", None::<String>, 1004],
        params![1, 104, 222, 1999, None::<String>, None::<String>, 1005],
        params![
            2,
            200,
            333,
            18,
            "",
            Some(r#"{"name":"doc.pdf","size":1}"#),
            901
        ],
        params![
            2,
            201,
            222,
            26,
            "yes",
            Some(r#"{"src_message":"hello there","src_logId":100}"#),
            902
        ],
        params![
            2,
            202,
            222,
            0,
            r#"{"feedType":1,"inviter":{"userId":222,"nickName":"Inviter"},"members":[{"userId":333,"nickName":""}]}"#,
            None::<String>,
            903
        ],
        params![3, 300, 777, 1, "hello channel", None::<String>, 5000],
        params![4, 400, 222, 1, "hello open", None::<String>, 801],
        params![4, 401, ME, 1, "mine", Some(r#"{"silence":true}"#), 802],
        params![5, 500, 444, 1, "hey", None::<String>, 700],
        params![
            6,
            599,
            ME,
            20,
            "",
            Some(r#"{"path":"4400001.emot_003.webp","name":"(emoticon)"}"#),
            100
        ],
        params![6, 600, ME, 1, "note to self", None::<String>, 101],
        params![7, 700, 222, 1, "hello hidden", None::<String>, 9000],
    ] {
        c.execute(msg, p).unwrap();
    }
    c.execute_batch(
        r#"UPDATE NTChatMessage SET revision = 1, extra = '{"modifyHistory":{"initMessage":"hello before"}}'
             WHERE chatId = 1 AND logId = 100;
           UPDATE NTChatMessage SET revision = 1 WHERE chatId = 1 AND logId = 101;
           UPDATE NTChatMessage SET revision = 1, extra = '{"modifyHistory":{"initMessage":"secret"}}'
             WHERE chatId = 1 AND logId = 103;"#,
    )
    .unwrap();
    Fixture {
        root,
        data,
        tmp,
        writer: c,
    }
}

fn ids<T>(v: &[T], f: impl Fn(&T) -> i64) -> Vec<i64> {
    v.iter().map(f).collect()
}

#[test]
fn rooms_titles_avatars_and_order() {
    let fx = fixture("rooms");
    let s = Snapshot::open(&fx.data, &acc(), &fx.tmp).unwrap();
    let rooms = s.rooms().unwrap();
    assert_eq!(ids(&rooms, |r| r.chat_id), [1, 2, 4, 5, 6]);

    let direct = &rooms[0];
    assert_eq!(direct.kind, RoomKind::Direct);
    assert_eq!(direct.title, "Friendo");
    assert_eq!(direct.avatars, ["https://x/f.jpg"]);
    assert_eq!((direct.unread, direct.member_count), (2, 0));
    assert_eq!(
        (direct.last_snippet.as_str(), direct.last_snippet_kind),
        ("secret oops", MsgKind::Text)
    );
    assert_eq!(direct.last_at, 1004);

    let group = &rooms[1];
    assert_eq!(
        (group.kind, group.title.as_str(), group.member_count),
        (RoomKind::Group, "Friendo, Third", 3)
    );
    assert_eq!(group.avatars, ["https://x/f.jpg"]);
    // Feed rows are skipped for the preview but still date the room.
    assert_eq!(
        (group.last_snippet.as_str(), group.last_snippet_kind),
        ("yes", MsgKind::Reply)
    );
    assert_eq!(group.last_at, 903);

    let open = &rooms[2];
    assert_eq!(
        (open.kind, open.title.as_str(), open.member_count),
        (RoomKind::Open, "Fun Club", 40)
    );
    assert_eq!(open.avatars, ["https://x/club.jpg"]);

    let open1 = &rooms[3];
    assert_eq!(
        (open1.kind, open1.title.as_str()),
        (RoomKind::Open, "Stranger")
    );
    assert_eq!(open1.avatars, ["https://x/s.jpg"]);
    assert_eq!(open1.last_at, 700);

    let memo = &rooms[4];
    assert_eq!((memo.kind, memo.title.as_str()), (RoomKind::Memo, "Me"));
    assert!(memo.avatars.is_empty());

    let json = serde_json::to_value(direct).unwrap();
    assert_eq!(json["chatId"], "1");
    assert_eq!(json["kind"], "direct");
    assert_eq!(json["lastSnippetKind"], "text");
}

#[test]
fn messages_paging_and_flags() {
    let fx = fixture("messages");
    // Added after the others; still only in the writer's WAL.
    fx.writer
        .execute("INSERT INTO NTChatMessage (chatId, logId, authorId, type, message, sentAt) VALUES (1, 105, 222, 1, 'from wal', 1006)", [])
        .unwrap();
    let s = Snapshot::open(&fx.data, &acc(), &fx.tmp).unwrap();

    let all = s.messages(1, None, 80).unwrap();
    assert_eq!(ids(&all, |m| m.log_id), [100, 101, 102, 103, 105]);
    let flags: Vec<_> = all
        .iter()
        .map(|m| (m.mine, m.unread_by_me, m.deleted))
        .collect();
    assert_eq!(
        flags,
        [
            (true, false, false),
            (false, false, false),
            (false, true, false),
            (false, true, true),
            (false, true, false)
        ]
    );
    assert_eq!(
        (all[0].author_name.as_str(), all[0].author_avatar.as_deref()),
        ("Me", None)
    );
    assert_eq!(
        (all[1].author_name.as_str(), all[1].author_avatar.as_deref()),
        ("Friendo", Some("https://x/f.jpg"))
    );
    let media = all[2].media.as_ref().unwrap();
    assert_eq!(
        (media.thumbs.as_slice(), media.full.as_slice()),
        (
            &["https://c/t?expires=1500".to_string()][..],
            &["https://c/f?expires=1500".to_string()][..]
        )
    );
    assert_eq!(
        (media.width, media.height, media.expires_at),
        (Some(4), Some(3), Some(1500))
    );
    assert!(all[1].media.is_none() && all[1].emoticon.is_none());
    let memo = s.messages(6, None, 80).unwrap();
    assert_eq!(
        (memo[0].kind, memo[0].emoticon.as_deref()),
        (
            MsgKind::Emoticon,
            Some("https://item.kakaocdn.net/dw/4400001.thum_003.png")
        )
    );
    assert_eq!((all[2].kind, all[2].text.as_str()), (MsgKind::Photo, ""));
    assert_eq!(
        (all[3].kind, all[3].text.as_str()),
        (MsgKind::Text, "secret\noops")
    );
    assert!(all[0].edited && all[1].edited && all[3].edited && !all[2].edited);
    assert_eq!(all[0].original.as_deref(), Some("hello before"));
    assert_eq!(all[1].original, None);
    assert_eq!(all[3].original.as_deref(), Some("secret"));

    assert_eq!(
        ids(&s.messages(1, Some(102), 1).unwrap(), |m| m.log_id),
        [101]
    );
    assert_eq!(
        ids(&s.messages_around(1, 102, 2).unwrap(), |m| m.log_id),
        [101, 102]
    );
    assert_eq!(
        ids(&s.messages_around(1, 102, 5).unwrap(), |m| m.log_id),
        [100, 101, 102, 103, 105]
    );
    assert!(s.messages(42, None, 10).unwrap().is_empty());

    let g = s.messages(2, None, 80).unwrap();
    assert_eq!(
        (g[0].kind, g[0].file_name.as_deref()),
        (MsgKind::File, Some("doc.pdf"))
    );
    assert_eq!(
        (g[1].kind, g[1].reply_to.as_deref()),
        (MsgKind::Reply, Some("hello there"))
    );
    assert_eq!(g[2].kind, MsgKind::System);
    assert_eq!(
        g[2].system,
        Some(System {
            kind: SystemKind::Invite,
            actor: Some("Inviter".into()),
            names: vec!["Third".into()]
        })
    );

    let open = s.messages(4, None, 80).unwrap();
    assert_eq!(
        (
            open[0].author_name.as_str(),
            open[0].author_avatar.as_deref()
        ),
        ("OpenAlias", Some("https://x/o.jpg"))
    );
    assert_eq!(
        (open[1].author_name.as_str(), open[1].mine),
        ("MyOpen", true)
    );
    assert_eq!(
        ids(&all, |m| m.silent as i64),
        [0, 1, 0, 0, 0],
        "silent flags"
    );
    assert!(open[1].silent && !open[0].silent);

    let json = serde_json::to_value(&all[2]).unwrap();
    assert_eq!(
        (
            json["media"]["expiresAt"].as_i64(),
            json["emoticon"].is_null()
        ),
        (Some(1500), true)
    );
    let json = serde_json::to_value(&all[3]).unwrap();
    assert_eq!(
        (json["logId"].as_str(), json["unreadByMe"].as_bool()),
        (Some("103"), Some(true))
    );
    assert_eq!(
        (json["edited"].as_bool(), json["original"].as_str()),
        (Some(true), Some("secret"))
    );
    let json = serde_json::to_value(&all[2]).unwrap();
    assert_eq!(
        (json["edited"].as_bool(), json["original"].is_null()),
        (Some(false), true)
    );
    assert_eq!(
        (
            json["silent"].as_bool(),
            serde_json::to_value(&all[1]).unwrap()["silent"].as_bool()
        ),
        (Some(false), Some(true))
    );
}

#[test]
fn unread_member_counts() {
    let fx = fixture("unread");
    let set = "UPDATE NTChatRoom SET watermarkKeys = ?2, watermarkValues = ?3 WHERE chatId = ?1";
    // 1:1: my own position lags behind lastSeenLogId (101).
    fx.writer
        .execute(set, params![1, members(&[ME, 222]), members(&[100, 101])])
        .unwrap();
    // Group of three plus 999, who left quietly.
    fx.writer
        .execute(
            set,
            params![
                2,
                members(&[ME, 222, 333, 999]),
                members(&[202, 200, 200, 0])
            ],
        )
        .unwrap();
    fx.writer
        .execute(
            "INSERT INTO NTChatMessage (chatId, logId, authorId, type, message, sentAt) VALUES (2, 150, 999, 0, ?1, 800)",
            [r#"{"feedType":2,"member":{"userId":999,"nickName":"Gone"},"hidden":true}"#],
        )
        .unwrap();
    let s = Snapshot::open(&fx.data, &acc(), &fx.tmp).unwrap();
    let counts = |chat| {
        s.messages(chat, None, 80)
            .unwrap()
            .iter()
            .map(|m| (m.log_id, m.unread))
            .collect::<Vec<_>>()
    };
    // 103 is deleted.
    assert_eq!(
        counts(1),
        [(100, Some(0)), (101, Some(0)), (102, Some(1)), (103, None)]
    );
    // 201: 333 has not read it (the author and the member who left are not counted); feeds show none.
    assert_eq!(
        counts(2),
        [(150, None), (200, Some(0)), (201, Some(1)), (202, None)]
    );
    // No read positions.
    assert!(counts(4).iter().all(|&(_, u)| u.is_none()));
    let json = serde_json::to_value(&s.messages(1, None, 80).unwrap()[2]).unwrap();
    assert_eq!(json["unread"], 1);
}

#[test]
fn search_and_deleted() {
    let fx = fixture("search");
    let s = Snapshot::open(&fx.data, &acc(), &fx.tmp).unwrap();
    let hits = s.search("HELLO", 200).unwrap();
    assert_eq!(ids(&hits, |h| h.message.log_id), [100, 400]);
    assert_eq!(
        (hits[0].room.chat_id, hits[1].room.title.as_str()),
        (1, "Fun Club")
    );
    assert_eq!(
        ids(&s.search("100%", 200).unwrap(), |h| h.message.log_id),
        [101]
    );
    assert!(s.search("_", 200).unwrap().is_empty());
    assert!(s.search("  ", 200).unwrap().is_empty());
    assert_eq!(s.search("hello", 1).unwrap().len(), 1);

    let del = s.deleted(10).unwrap();
    assert_eq!(ids(&del, |h| h.message.log_id), [103]);
    assert!(del[0].message.deleted);
}

#[test]
fn business_rooms_when_not_hidden() {
    let fx = fixture("business");
    fx.writer
        .execute(
            "UPDATE NTChatMessage SET type = 16385 WHERE logId = 300",
            [],
        )
        .unwrap();
    let mut s = Snapshot::open(&fx.data, &acc(), &fx.tmp).unwrap();
    assert!(!s.rooms().unwrap().iter().any(|r| r.chat_id == 3));
    assert!(s.search("channel", 10).unwrap().is_empty());
    assert_eq!(ids(&s.deleted(10).unwrap(), |h| h.message.log_id), [103]);

    s.set_hide_business(false);
    let rooms = s.rooms().unwrap();
    assert_eq!(ids(&rooms, |r| r.chat_id), [3, 1, 2, 4, 5, 6]);
    assert_eq!(
        (
            rooms[0].kind,
            rooms[0].title.as_str(),
            rooms[0].avatars.as_slice()
        ),
        (
            RoomKind::Direct,
            "Shop",
            &["https://x/shop.jpg".to_string()][..]
        )
    );
    assert_eq!(
        ids(&s.search("channel", 10).unwrap(), |h| h.message.log_id),
        [300]
    );
    assert_eq!(
        ids(&s.deleted(10).unwrap(), |h| h.message.log_id),
        [300, 103]
    );
}

#[test]
fn messages_after_per_room() {
    let fx = fixture("after");
    let s = Snapshot::open(&fx.data, &acc(), &fx.tmp).unwrap();
    let last = s.last_log_ids().unwrap();
    assert_eq!(
        (last[&1], last[&2], last[&3], last[&7]),
        (104, 202, 300, 700)
    );
    assert!(s.messages_after(&last, 50).unwrap().is_empty());
    drop(s);

    let msg = "INSERT INTO NTChatMessage (chatId, logId, authorId, type, message, attachment, sentAt) VALUES (?1,?2,?3,?4,?5,?6,?7)";
    for p in [
        params![1, 106, 222, 1, "quiet", Some(r#"{"silence":true}"#), 2000],
        params![1, 107, ME, 1, "mine", None::<String>, 2001],
        params![3, 301, 777, 1, "ad", None::<String>, 2002],
        params![9, 900, 222, 1, "new room", None::<String>, 2003],
    ] {
        fx.writer.execute(msg, p).unwrap();
    }
    fx.writer
        .execute("INSERT INTO NTChatRoom (chatId, linkId, type, chatName, displayMemberIds) VALUES (9, 0, 1, 'New', ?1)", params![members(&[222])])
        .unwrap();
    let s = Snapshot::open(&fx.data, &acc(), &fx.tmp).unwrap();
    let new = s.messages_after(&last, 50).unwrap();
    let keys: Vec<_> = new
        .iter()
        .map(|h| (h.room.chat_id, h.message.log_id))
        .collect();
    assert_eq!(keys, [(9, 900), (1, 106), (1, 107)]);
    assert!(new[1].message.silent && new[2].message.mine);
    assert_eq!(s.messages_after(&last, 1).unwrap().len(), 2);
}

#[test]
fn drop_removes_copy_and_originals_untouched() {
    let fx = fixture("drop");
    let src = db_dir(&fx.data).join(db_name(ME as u64, UUID));
    let before = std::fs::read(&src).unwrap();
    let s = Snapshot::open(&fx.data, &acc(), &fx.tmp).unwrap();
    s.rooms().unwrap();
    assert!(std::fs::read_dir(&fx.tmp).unwrap().count() > 0);
    drop(s);
    assert_eq!(std::fs::read_dir(&fx.tmp).unwrap().count(), 0);
    assert_eq!(std::fs::read(&src).unwrap(), before);
}

#[test]
fn verify_and_wrong_key() {
    let fx = fixture("verify");
    verify(&fx.data, &acc()).unwrap();
    let other = Account {
        user_id: 222,
        uuid: UUID.into(),
    };
    assert!(matches!(verify(&fx.data, &other), Err(Error::DbNotFound)));
    assert!(matches!(
        Snapshot::open(&fx.data, &other, &fx.tmp),
        Err(Error::DbNotFound)
    ));
    fx.writer
        .execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
        .unwrap();
    let dir = db_dir(&fx.data);
    std::fs::copy(
        dir.join(db_name(ME as u64, UUID)),
        dir.join(db_name(222, UUID)),
    )
    .unwrap();
    assert!(matches!(
        Snapshot::open(&fx.data, &other, &fx.tmp),
        Err(Error::WrongKey)
    ));
    assert_eq!(std::fs::read_dir(&fx.tmp).unwrap().count(), 0);
}
