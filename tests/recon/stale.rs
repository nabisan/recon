use recon::{Checked, Key, Recon, State};
use venue::Side;

use crate::common::{cfg, fill, id, ledger, snapshot, ts};

pub(crate) fn stale_snapshot_changes_nothing() {
    let l = ledger(&[fill("e1", "PERP", Side::Buy, "10", "50000", "0")]);
    let mut r = Recon::new(cfg(2));
    let mut out = Vec::new();
    let key = Key::Position(id("PERP"));
    let off = snapshot(5, 1, &[("PERP", "20", "50000")], &[]);
    assert_eq!(
        r.check(&l, &off, &mut out),
        Checked::Compared { id: 5, keys: 1 }
    );
    let before = r.state(key);
    assert_eq!(
        before,
        State::Suspect {
            seen: 1,
            first: ts(1).recv
        }
    );
    for id in [5, 4] {
        let s = snapshot(id, 2, &[("PERP", "20", "50000")], &[]);
        assert_eq!(r.check(&l, &s, &mut out), Checked::Stale { id, last: 5 });
        assert_eq!(out, Vec::new());
        assert_eq!(r.state(key), before);
    }
}
