//! Runs the whole pipeline against the local app data and prints only counts and timings.
//!
//! `cargo run --release -p peek-core --example probe`

use std::sync::atomic::AtomicBool;
use std::time::Instant;

use peek_core::{Account, Snapshot};

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let home = std::env::var("HOME")?;
    let data =
        std::path::PathBuf::from(home).join("Library/Containers/com.kakao.KakaoTalkMac/Data");

    let uuid = peek_core::device_uuid()?;
    println!("uuid ok");
    let hashes = peek_core::account_hashes(&data)?;
    println!("hashes found {}", hashes.len());

    let t = Instant::now();
    let user_id = peek_core::find_user_id(&hashes, |_| {}, &AtomicBool::new(false))?;
    println!(
        "user id found in {:.1}s ({} digits)",
        t.elapsed().as_secs_f64(),
        user_id.to_string().len()
    );

    let acc = Account { user_id, uuid };
    peek_core::verify(&data, &acc)?;
    println!("db verified");

    let tmp = std::env::temp_dir().join("peek-probe");
    std::fs::create_dir_all(&tmp)?;
    let t = Instant::now();
    let mut snap = Snapshot::open(&data, &acc, &tmp)?;
    println!("snapshot open {:.0} ms", ms(t));

    for pass in 1..=2 {
        println!("-- pass {pass}");
        let t = Instant::now();
        let rooms = snap.rooms()?;
        println!("rooms {} ({:.0} ms)", rooms.len(), ms(t));
        println!(
            "unread rooms {}",
            rooms.iter().filter(|r| r.unread > 0).count()
        );
        if pass == 1 {
            use peek_core::RoomKind::*;
            let n = |f: &dyn Fn(&peek_core::Room) -> bool| rooms.iter().filter(|r| f(r)).count();
            println!(
                "kinds direct {} group {} open {} memo {}",
                n(&|r| r.kind == Direct),
                n(&|r| r.kind == Group),
                n(&|r| r.kind == Open),
                n(&|r| r.kind == Memo)
            );
            println!(
                "rooms with empty title {}, with avatar {}, with snippet {}",
                n(&|r| r.title.is_empty()),
                n(&|r| !r.avatars.is_empty()),
                n(&|r| !r.last_snippet.is_empty())
            );
            let (mut msgs, mut nameless, mut unread_by_me, mut silent) = (0, 0, 0, 0);
            for r in rooms.iter().take(20) {
                for m in snap.messages(r.chat_id, None, 80)? {
                    msgs += 1;
                    nameless += m.author_name.is_empty() as usize;
                    unread_by_me += m.unread_by_me as usize;
                    silent += m.silent as usize;
                }
            }
            println!(
                "top 20 rooms: messages {msgs}, no author name {nameless}, unread by me {unread_by_me}, silent {silent}"
            );
            let mut silent_all = 0;
            for r in &rooms {
                silent_all += snap
                    .messages(r.chat_id, None, 1000)?
                    .iter()
                    .filter(|m| m.silent)
                    .count();
            }
            println!("silent in all rooms (latest 1000 each) {silent_all}");
            if std::env::args().any(|a| a == "--media") {
                media_report(&snap, &rooms)?;
            }
            if std::env::args().any(|a| a == "--system") {
                system_report(&snap, &rooms)?;
            }
            if std::env::args().any(|a| a == "--unread") {
                unread_report(&snap, &rooms)?;
            }
            if std::env::args().any(|a| a == "--notify") {
                notify_report(&mut snap)?;
            }
        }
        if let Some(r) = rooms.first() {
            let t = Instant::now();
            println!(
                "messages in first room {} ({:.0} ms)",
                snap.messages(r.chat_id, None, 80)?.len(),
                ms(t)
            );
        }
        let t = Instant::now();
        println!("deleted {} ({:.0} ms)", snap.deleted(300)?.len(), ms(t));
        for q in ["a", "zqxjv"] {
            let t = Instant::now();
            let hits = snap.search(q, 200)?;
            println!("search {:?} {} ({:.0} ms)", q, hits.len(), ms(t));
            if let Some(h) = hits.first() {
                let t = Instant::now();
                let n = snap
                    .messages_around(h.room.chat_id, h.message.log_id, 80)?
                    .len();
                println!("messages around first hit {} ({:.0} ms)", n, ms(t));
            }
        }
    }

    drop(snap);
    println!("copies left {}", std::fs::read_dir(&tmp)?.count());
    Ok(())
}

/// Business rooms and the queries used for notifications (`--notify`).
fn notify_report(snap: &mut Snapshot) -> Result<(), Box<dyn std::error::Error>> {
    let t = Instant::now();
    let last = snap.last_log_ids()?;
    println!("  last log ids {} rooms ({:.0} ms)", last.len(), ms(t));
    // Pretend every room's last 3 log ids are new.
    let mut after = last.clone();
    for v in after.values_mut() {
        *v -= 3;
    }
    let t = Instant::now();
    let new = snap.messages_after(&after, 20)?;
    println!(
        "  messages after {} (silent {}) ({:.0} ms)",
        new.len(),
        new.iter().filter(|h| h.message.silent).count(),
        ms(t)
    );
    let t = Instant::now();
    println!(
        "  deleted(500) {} ({:.0} ms)",
        snap.deleted(500)?.len(),
        ms(t)
    );
    snap.set_hide_business(false);
    let t = Instant::now();
    let rooms = snap.rooms()?;
    println!(
        "  rooms with business {} ({:.0} ms), empty titles {}",
        rooms.len(),
        ms(t),
        rooms.iter().filter(|r| r.title.is_empty()).count()
    );
    snap.set_hide_business(true);
    Ok(())
}

/// Feed notice counts per kind and room previews that fall back to notices (`--system`).
fn system_report(
    snap: &Snapshot,
    rooms: &[peek_core::Room],
) -> Result<(), Box<dyn std::error::Error>> {
    use std::collections::BTreeMap;
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for r in rooms {
        for m in snap.messages(r.chat_id, None, 100_000)? {
            if m.kind != peek_core::MsgKind::System {
                continue;
            }
            let key = match &m.system {
                None => "hidden".to_owned(),
                Some(s) => format!("{:?}", s.kind),
            };
            *counts.entry(key).or_default() += 1;
            if let Some(s) = &m.system {
                let empty = s.names.iter().filter(|n| n.is_empty()).count()
                    + s.actor.as_ref().is_some_and(|a| a.is_empty()) as usize;
                *counts.entry("empty names".into()).or_default() += empty;
                if s.names.len() > 3 {
                    *counts.entry("more than 3 names".into()).or_default() += 1;
                }
            }
        }
    }
    println!("  system {counts:?}");
    println!(
        "  previews: system kind {}, empty {}",
        rooms
            .iter()
            .filter(|r| r.last_snippet_kind == peek_core::MsgKind::System)
            .count(),
        rooms.iter().filter(|r| r.last_snippet.is_empty()).count()
    );
    Ok(())
}

/// Media/emoticon URL counts and CDN status vs. predicted expiry (`--media`). Prints no URLs.
fn media_report(
    snap: &Snapshot,
    rooms: &[peek_core::Room],
) -> Result<(), Box<dyn std::error::Error>> {
    use std::collections::BTreeMap;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_secs() as i64;
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut samples: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for r in rooms {
        for m in snap.messages(r.chat_id, None, 200)? {
            let kind = format!("{:?}{}", m.kind, if m.deleted { "(deleted)" } else { "" });
            if let Some(md) = &m.media {
                let live = md.expires_at.is_none_or(|e| e > now);
                *counts
                    .entry(format!("{kind} media, thumbs {}", !md.thumbs.is_empty()))
                    .or_default() += 1;
                *counts
                    .entry(format!("{kind} media, predicted live {live}"))
                    .or_default() += 1;
                let url = md
                    .thumbs
                    .first()
                    .or(md.full.first())
                    .cloned()
                    .unwrap_or_default();
                samples
                    .entry(format!("{kind} predicted live {live}"))
                    .or_default()
                    .push(url);
            }
            if let Some(u) = &m.emoticon {
                *counts.entry(format!("{kind} emoticon url")).or_default() += 1;
                let ext = if u.contains(".thum_") { "thum" } else { "emot" };
                samples
                    .entry(format!("{kind} {ext}"))
                    .or_default()
                    .push(u.clone());
            } else if m.kind == peek_core::MsgKind::Emoticon {
                *counts
                    .entry(format!("{kind} without emoticon url"))
                    .or_default() += 1;
            }
        }
    }
    for (k, v) in &counts {
        println!("  {k}: {v}");
    }
    for (k, urls) in samples {
        let mut status: BTreeMap<String, usize> = BTreeMap::new();
        for u in urls.iter().take(25) {
            let out = std::process::Command::new("/usr/bin/curl")
                .args([
                    "-s",
                    "-o",
                    "/dev/null",
                    "-r",
                    "0-15",
                    "-m",
                    "10",
                    "-A",
                    "Mozilla/5.0",
                    "-w",
                    "%{http_code} %{content_type}",
                    u,
                ])
                .output()?;
            *status
                .entry(String::from_utf8_lossy(&out.stdout).into_owned())
                .or_default() += 1;
        }
        println!("  http {k} (of {}): {status:?}", urls.len());
    }
    Ok(())
}

/// Per-message unread-member counts (`--unread`): coverage, distribution, monotonicity. Counts only.
fn unread_report(
    snap: &Snapshot,
    rooms: &[peek_core::Room],
) -> Result<(), Box<dyn std::error::Error>> {
    use std::collections::BTreeMap;
    let bucket = |n: u32| match n {
        0 => "0",
        1 => "1",
        2..=5 => "2-5",
        6..=20 => "6-20",
        _ => ">20",
    };
    let (mut with, mut without) = (0, 0);
    let mut by_kind: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut dist: BTreeMap<&str, usize> = BTreeMap::new();
    let mut latest_mine: BTreeMap<String, usize> = BTreeMap::new();
    let (mut drops1, mut drops_more, mut old_nonzero, mut old_total) = (0, 0, 0, 0);
    let (mut me_unread_but_zero, mut me_unread) = (0, 0);
    let (mut over_members, mut slowest) = (0, 0f64);
    for r in rooms {
        let t = Instant::now();
        let msgs = snap.messages(r.chat_id, None, 200)?;
        slowest = slowest.max(ms(t));
        let counted: Vec<_> = msgs.iter().filter_map(|m| Some((m, m.unread?))).collect();
        let e = by_kind.entry(format!("{:?}", r.kind)).or_default();
        if counted.is_empty() {
            without += 1;
            e.1 += 1;
            continue;
        }
        with += 1;
        e.0 += 1;
        for &(m, n) in &counted {
            *dist.entry(bucket(n)).or_default() += 1;
            if m.unread_by_me {
                me_unread += 1;
                me_unread_but_zero += (n == 0) as usize;
            }
            if r.member_count > 0 && n >= r.member_count {
                over_members += 1;
            }
        }
        for w in counted.windows(2) {
            let (a, b) = (w[0].1, w[1].1);
            if b + 1 == a {
                drops1 += 1;
            } else if b + 1 < a {
                drops_more += 1;
            }
        }
        // Oldest fifth of the loaded page.
        for &(_, n) in counted.iter().take(counted.len() / 5) {
            old_total += 1;
            old_nonzero += (n > 0) as usize;
        }
        if let Some(&(_, n)) = counted.iter().rev().find(|(m, _)| m.mine) {
            *latest_mine
                .entry(format!("{:?} {}", r.kind, bucket(n)))
                .or_default() += 1;
        }
    }
    println!("  rooms with counts {with}, without {without}");
    println!("  by kind (with, without) {by_kind:?}");
    println!("  count distribution {dist:?}");
    println!("  decreases by 1 {drops1}, by more {drops_more}");
    println!("  oldest fifth non-zero {old_nonzero} of {old_total}");
    println!("  unread by me but count 0: {me_unread_but_zero} of {me_unread}");
    println!("  count >= member count (groups) {over_members}");
    println!("  latest own message {latest_mine:?}");
    println!("  slowest room page {slowest:.0} ms");
    Ok(())
}
