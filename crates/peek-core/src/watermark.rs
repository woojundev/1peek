//! Per-member read positions of a room, used for each message's unread-member count.

use std::collections::HashSet;

/// Members' last read logId (inclusive) in one room.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Watermarks {
    reads: Vec<(i64, i64)>,
    cap: u32,
}

impl Watermarks {
    /// `keys`/`values` are the room's index-aligned binary plist integer arrays (userId → logId).
    /// `left` members are dropped. My own position is at least `my_last_seen` (mine lags behind).
    /// `None` when the room has no usable watermarks.
    pub(crate) fn parse(
        keys: &[u8],
        values: &[u8],
        me: i64,
        my_last_seen: i64,
        left: &HashSet<i64>,
        active_members: i64,
    ) -> Option<Watermarks> {
        let keys: Vec<i64> = plist::from_bytes(keys).ok()?;
        let values: Vec<i64> = plist::from_bytes(values).ok()?;
        if keys.is_empty() || keys.len() != values.len() {
            return None;
        }
        let reads: Vec<(i64, i64)> = keys
            .into_iter()
            .zip(values)
            .filter(|(id, _)| !left.contains(id))
            .map(|(id, wm)| (id, if id == me { wm.max(my_last_seen) } else { wm }))
            .collect();
        let members = if active_members > 0 {
            active_members as usize
        } else {
            reads.len()
        };
        Some(Watermarks {
            cap: members.saturating_sub(1) as u32,
            reads,
        })
    }

    /// Members other than the author who have not read up to `log_id`.
    pub(crate) fn unread(&self, log_id: i64, author: i64) -> u32 {
        let n = self
            .reads
            .iter()
            .filter(|&&(id, wm)| id != author && wm < log_id)
            .count() as u32;
        n.min(self.cap)
    }
}

/// Membership changes in a feed row's JSON: `(userId, still a member)`.
pub(crate) fn membership(json: &str) -> Vec<(i64, bool)> {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else {
        return Vec::new();
    };
    let id = |p: &serde_json::Value| p.get("userId")?.as_i64();
    let members = |present| {
        v["members"]
            .as_array()
            .map(|a| a.iter().filter_map(id).map(|i| (i, present)).collect())
            .unwrap_or_default()
    };
    match v["feedType"].as_i64() {
        // invite, open chat join
        Some(1 | 4) => members(true),
        // leave (also quiet and kicked), open chat kick
        Some(2 | 6) => id(&v["member"]).map(|i| (i, false)).into_iter().collect(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bplist(v: &[i64]) -> Vec<u8> {
        let mut out = Vec::new();
        plist::to_writer_binary(&mut out, &v.to_vec()).unwrap();
        out
    }

    fn wm(keys: &[i64], values: &[i64], left: &[i64], active: i64) -> Option<Watermarks> {
        Watermarks::parse(
            &bplist(keys),
            &bplist(values),
            1,
            0,
            &left.iter().copied().collect(),
            active,
        )
    }

    #[test]
    fn counts_members_behind_except_author() {
        // Me (1) and members 2..=5; 4 has left.
        let w = wm(&[1, 2, 3, 4, 5], &[50, 10, 20, 5, 30], &[4], 4).unwrap();
        assert_eq!(w.unread(10, 2), 0); // the author (2) is not counted
        assert_eq!(w.unread(10, 9), 0);
        assert_eq!(w.unread(11, 9), 1); // only 2 is behind 11
        assert_eq!(w.unread(11, 2), 0); // … and 2 wrote it
        assert_eq!(w.unread(25, 1), 2); // 2 and 3
        assert_eq!(w.unread(31, 1), 3); // 2, 3, 5 (left 4 not counted)
        assert_eq!(w.unread(51, 2), 3); // 1, 3, 5
        // Reads are inclusive.
        assert_eq!(w.unread(30, 1), 2);
    }

    #[test]
    fn my_position_uses_last_seen() {
        let w = Watermarks::parse(
            &bplist(&[1, 2]),
            &bplist(&[5, 100]),
            1,
            90,
            &HashSet::new(),
            2,
        )
        .unwrap();
        assert_eq!(w.unread(90, 2), 0);
        assert_eq!(w.unread(91, 2), 1);
    }

    #[test]
    fn capped_by_members() {
        // Author not among keys: everyone counts, but never more than members − 1.
        let w = wm(&[1, 2, 3], &[0, 0, 0], &[], 3).unwrap();
        assert_eq!(w.unread(10, 9), 2);
        assert_eq!(w.unread(10, 2), 2);
        let w = wm(&[1, 2, 3], &[0, 0, 0], &[], 0).unwrap();
        assert_eq!(w.unread(10, 9), 2);
        // Memo room: only me.
        assert_eq!(wm(&[1], &[0], &[], 1).unwrap().unread(10, 1), 0);
    }

    #[test]
    fn rejects_bad_blobs() {
        assert_eq!(wm(&[], &[], &[], 2), None);
        assert_eq!(wm(&[1, 2], &[3], &[], 2), None);
        assert_eq!(
            Watermarks::parse(b"nope", &bplist(&[1]), 1, 0, &HashSet::new(), 2),
            None
        );
    }

    #[test]
    fn membership_feeds() {
        assert_eq!(
            membership(
                r#"{"feedType":1,"inviter":{"userId":1},"members":[{"userId":2},{"userId":3}]}"#
            ),
            [(2, true), (3, true)]
        );
        assert_eq!(
            membership(r#"{"feedType":2,"member":{"userId":2},"hidden":true}"#),
            [(2, false)]
        );
        assert_eq!(
            membership(r#"{"feedType":4,"members":[{"userId":5}]}"#),
            [(5, true)]
        );
        assert_eq!(
            membership(r#"{"feedType":6,"member":{"userId":7}}"#),
            [(7, false)]
        );
        assert!(membership(r#"{"feedType":14,"logId":3,"hidden":true}"#).is_empty());
        assert!(membership("not json").is_empty());
    }
}
