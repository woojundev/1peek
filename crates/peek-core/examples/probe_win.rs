//! Windows: reads the recipe from the running KakaoTalk, opens a snapshot and prints only counts
//! and timings. `cargo run --release -p peek-core --example probe_win`

#[cfg(windows)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::sync::atomic::AtomicBool;
    use std::time::Instant;

    use peek_core::{Snapshot, WinAccount};

    let data = std::path::PathBuf::from(std::env::var("LOCALAPPDATA")?).join("Kakao/Talk");
    let dirs = peek_core::account_dirs(&data);
    println!("account folders {}", dirs.len());
    let dir = dirs.into_iter().next().ok_or("no account")?;
    let devices = peek_core::device_keys()?;
    println!("device keys {}", devices.len());
    let t = Instant::now();
    let (recipe, device) = peek_core::read_recipe(&dir, &devices, |_| {}, &AtomicBool::new(false))?;
    println!("recipe found in {:.1}s", t.elapsed().as_secs_f64());
    let acc = WinAccount {
        dir,
        recipe,
        device,
    };
    peek_core::verify_win(&acc)?;
    let tmp = std::env::temp_dir().join("peek-probe-win");
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp)?;
    for _ in 0..2 {
        let t = Instant::now();
        let snap = Snapshot::open_win(
            &acc,
            &tmp,
            &std::env::temp_dir().join("peek-probe-originals"),
        )?;
        println!("snapshot open {:.0} ms", t.elapsed().as_secs_f64() * 1000.0);
        let rooms = snap.rooms()?;
        let unread: u32 = rooms.iter().map(|r| r.unread).sum();
        let untitled = rooms.iter().filter(|r| r.title.is_empty()).count();
        println!(
            "rooms {} unread {} untitled {}",
            rooms.len(),
            unread,
            untitled
        );
        let mut msgs = 0;
        let mut counted = 0;
        for r in &rooms {
            let m = snap.messages(r.chat_id, None, 2000)?;
            msgs += m.len();
            counted += m.iter().filter(|x| x.unread.is_some()).count();
        }
        let del = snap.deleted(2000)?;
        let restored = del.iter().filter(|h| !h.message.text.is_empty()).count();
        println!(
            "messages {msgs} with unread count {counted} deleted {} restored {restored}",
            del.len()
        );
    }
    println!("tmp left {}", std::fs::read_dir(&tmp)?.count());
    Ok(())
}

#[cfg(not(windows))]
fn main() {}
