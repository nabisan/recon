use expect_test::expect;
use recon::{Key, Recon, State};
use venue::{Qty, Side};

use crate::common::{cfg, check, coid, fill, ledger, line, mirror, snapshot, ts};

pub(crate) fn fill_gap_breaks_at_once_and_clears_when_clean() {
    let l = ledger(&[fill("e1", "PERP", Side::Buy, "10", "50000", "0")]);
    let mut r = Recon::new(cfg(3));
    let mut out = Vec::new();
    for _ in 0..2 {
        r.fill_gap(
            coid(7),
            Qty::lit("20"),
            Qty::lit("10"),
            ts(1).recv,
            &mut out,
        );
        println!("fill gap c7");
        for f in &out {
            println!("  {}", line(f));
        }
    }
    assert_eq!(
        r.state(Key::Fills(coid(7))),
        State::Broken { since: ts(1).recv }
    );
    check(&mut r, &l, &snapshot(1, 2, &[("PERP", "20", "50000")], &[]));
    check(&mut r, &l, &mirror(&l, 2, 3));
    assert!(r.clean());
    expect!(
        r"
        fill gap c7
          break fills c7 ours 10 venue 20 @1
        fill gap c7
        snapshot 1 keys 1
          suspect position PERP ours 10 venue 20 @2
        snapshot 2 keys 1
          avg PERP entry 50000 basis 50000 venue 50000
          cleared fills c7 @3
        "
    );
}
