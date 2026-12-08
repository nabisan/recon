use expect_test::expect;
use recon::{Key, Recon, State};
use venue::{Amount, Side};

use crate::common::{cfg, check, fill, id, ledger, mirror, settlement, sym, transfer};

pub(crate) fn one_key_off_breaks_on_the_nth_snapshot() {
    let l = ledger(&[
        transfer("t1", "BTC", "1"),
        fill("e1", "PERP", Side::Buy, "1000", "50000", "0.00001"),
        fill("e2", "PERP", Side::Sell, "500", "51000", "0.00001"),
        fill("e3", "OPT", Side::Buy, "0.1", "0.04", "0.00003"),
    ]);
    let keys = [
        Key::Position(id("PERP")),
        Key::Cash(sym("BTC")),
        Key::Unsettled(sym("BTC")),
    ];
    for key in keys {
        let mut r = Recon::new(cfg(3));
        println!("perturb {key}");
        for n in 1..=4 {
            let mut s = mirror(&l, n, i64::try_from(n).expect("small"));
            if n < 4 {
                match key {
                    Key::Position(_) => {
                        let q = s.positions[1].qty;
                        s.positions[1].qty += q;
                    }
                    Key::Cash(_) => s.balances[0].cash -= Amount::lit("0.001"),
                    _ => s.balances[0].unsettled = Amount::from_raw(0),
                }
            }
            check(&mut r, &l, &s);
            for other in keys.iter().filter(|&&k| k != key) {
                assert_eq!(r.state(*other), State::Clean);
            }
        }
        assert!(r.clean());
    }
    expect!(
        r"
        perturb position PERP
        snapshot 1 keys 4
          avg OPT entry 0.04 basis 0.04 venue 0.04
          suspect position PERP ours 500 venue 1000 @1
        snapshot 2 keys 4
          avg OPT entry 0.04 basis 0.04 venue 0.04
        snapshot 3 keys 4
          avg OPT entry 0.04 basis 0.04 venue 0.04
          break position PERP ours 500 venue 1000 @3
        snapshot 4 keys 4
          avg OPT entry 0.04 basis 0.04 venue 0.04
          cleared position PERP @4
          avg PERP entry 50000 basis 50000 venue 50000
        perturb cash BTC
        snapshot 1 keys 4
          avg OPT entry 0.04 basis 0.04 venue 0.04
          avg PERP entry 50000 basis 50000 venue 50000
          suspect cash BTC ours 0.99595 venue 0.99495 @1
        snapshot 2 keys 4
          avg OPT entry 0.04 basis 0.04 venue 0.04
          avg PERP entry 50000 basis 50000 venue 50000
        snapshot 3 keys 4
          avg OPT entry 0.04 basis 0.04 venue 0.04
          avg PERP entry 50000 basis 50000 venue 50000
          break cash BTC ours 0.99595 venue 0.99495 @3
        snapshot 4 keys 4
          avg OPT entry 0.04 basis 0.04 venue 0.04
          avg PERP entry 50000 basis 50000 venue 50000
          cleared cash BTC @4
        perturb unsettled BTC
        snapshot 1 keys 4
          avg OPT entry 0.04 basis 0.04 venue 0.04
          avg PERP entry 50000 basis 50000 venue 50000
          suspect unsettled BTC ours 0.000196078 venue 0 @1
        snapshot 2 keys 4
          avg OPT entry 0.04 basis 0.04 venue 0.04
          avg PERP entry 50000 basis 50000 venue 50000
        snapshot 3 keys 4
          avg OPT entry 0.04 basis 0.04 venue 0.04
          avg PERP entry 50000 basis 50000 venue 50000
          break unsettled BTC ours 0.000196078 venue 0 @3
        snapshot 4 keys 4
          avg OPT entry 0.04 basis 0.04 venue 0.04
          avg PERP entry 50000 basis 50000 venue 50000
          cleared unsettled BTC @4
        "
    );
}

pub(crate) fn venue_settles_before_the_event() {
    let mut l = ledger(&[
        transfer("t1", "BTC", "1"),
        fill("e1", "PERP", Side::Buy, "1000", "47589", "0"),
        fill("e2", "PERP", Side::Sell, "1000", "48000", "0"),
    ]);
    let mut r = Recon::new(cfg(2));
    let early = mirror(&l, 1, 1);
    let mut settled = early.clone();
    let swept = settled.balances[0].unsettled;
    settled.balances[0].cash += swept;
    settled.balances[0].unsettled = Amount::from_raw(0);
    check(&mut r, &l, &early);
    settled.id = 2;
    settled.ts = crate::common::ts(2);
    check(&mut r, &l, &settled);
    crate::common::book(&mut l, &settlement("s1", "BTC", &[]));
    check(&mut r, &l, &mirror(&l, 3, 3));
    assert!(r.clean());
    expect!(
        r"
        snapshot 1 keys 2
        snapshot 2 keys 2
          suspect cash BTC ours 1 venue 1.000179926 @2
          suspect unsettled BTC ours 0.000179926 venue 0 @2
        snapshot 3 keys 1
        "
    );
}
