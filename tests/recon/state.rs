use expect_test::expect;
use recon::{Key, Recon, State};
use venue::Side;

use crate::common::{cfg, check, fill, id, ledger, snapshot, ts};

fn run(confirm: u32, venue: &[&str]) {
    let l = ledger(&[fill("e1", "PERP", Side::Buy, "10", "50000", "0")]);
    let mut r = Recon::new(cfg(confirm));
    println!("confirm {confirm}");
    for (n, q) in (1..).zip(venue) {
        let i = i64::try_from(n).expect("small");
        check(&mut r, &l, &snapshot(n, i, &[("PERP", q, "50000")], &[]));
    }
}

pub(crate) fn every_transition_for_confirm_one_two_three() {
    run(1, &["10", "20", "20", "10"]);
    run(2, &["20", "10", "20", "20", "30", "10"]);
    run(3, &["20", "30", "20", "10"]);
    expect!(
        r"
        confirm 1
        snapshot 1 keys 1
          avg PERP entry 50000 basis 50000 venue 50000
        snapshot 2 keys 1
          break position PERP ours 10 venue 20 @2
        snapshot 3 keys 1
        snapshot 4 keys 1
          cleared position PERP @4
          avg PERP entry 50000 basis 50000 venue 50000
        confirm 2
        snapshot 1 keys 1
          suspect position PERP ours 10 venue 20 @1
        snapshot 2 keys 1
          avg PERP entry 50000 basis 50000 venue 50000
        snapshot 3 keys 1
          suspect position PERP ours 10 venue 20 @3
        snapshot 4 keys 1
          break position PERP ours 10 venue 20 @4
        snapshot 5 keys 1
        snapshot 6 keys 1
          cleared position PERP @6
          avg PERP entry 50000 basis 50000 venue 50000
        confirm 3
        snapshot 1 keys 1
          suspect position PERP ours 10 venue 20 @1
        snapshot 2 keys 1
        snapshot 3 keys 1
          break position PERP ours 10 venue 20 @3
        snapshot 4 keys 1
          cleared position PERP @4
          avg PERP entry 50000 basis 50000 venue 50000
        "
    );
}

pub(crate) fn broken_since_the_first_mismatch() {
    let l = ledger(&[fill("e1", "PERP", Side::Buy, "10", "50000", "0")]);
    let mut r = Recon::new(cfg(3));
    let mut out = Vec::new();
    let key = Key::Position(id("PERP"));
    for n in 1..=3 {
        r.check(
            &l,
            &snapshot(
                n,
                i64::try_from(n).expect("small"),
                &[("PERP", "20", "1")],
                &[],
            ),
            &mut out,
        );
    }
    assert_eq!(r.state(key), State::Broken { since: ts(1).recv });
    assert_eq!(r.broken().collect::<Vec<_>>(), vec![key]);
    assert!(!r.clean());
}
