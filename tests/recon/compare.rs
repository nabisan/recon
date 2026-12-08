use expect_test::expect;
use recon::{Config, Recon};
use venue::{Amount, Side};

use crate::common::{cfg, check, fill, ledger, snapshot, sym, transfer};

pub(crate) fn missing_sides_are_zero() {
    let l = ledger(&[
        transfer("t1", "BTC", "1"),
        fill("e1", "PERP", Side::Buy, "10", "50000", "0"),
    ]);
    let mut r = Recon::new(cfg(1));
    check(
        &mut r,
        &l,
        &snapshot(1, 1, &[("OPT", "0.1", "0.04")], &[("USDC", "5", "0")]),
    );
    expect!(
        r"
        snapshot 1 keys 4
          break position OPT ours 0 venue 0.1 @1
          break position PERP ours 10 venue 0 @1
          break cash BTC ours 1 venue 0 @1
          break cash USDC ours 0 venue 5 @1
        "
    );
}

pub(crate) fn tolerance_per_asset_and_exact_qty() {
    let l = ledger(&[
        transfer("t1", "BTC", "1"),
        transfer("t2", "USDC", "100"),
        fill("e1", "LIN", Side::Buy, "0.0001", "3000", "0"),
    ]);
    let mut r = Recon::new(Config {
        confirm: 1,
        tolerance: vec![(sym("BTC"), Amount::lit("0.00000001"))],
    });
    check(
        &mut r,
        &l,
        &snapshot(
            1,
            1,
            &[("LIN", "0.0002", "3000")],
            &[("BTC", "1.00000001", "0"), ("USDC", "100.000000001", "0")],
        ),
    );
    check(
        &mut r,
        &l,
        &snapshot(
            2,
            2,
            &[("LIN", "0.0001", "3000")],
            &[("BTC", "0.99999998", "0"), ("USDC", "100", "0")],
        ),
    );
    expect!(
        r"
        snapshot 1 keys 3
          break position LIN ours 0.0001 venue 0.0002 @1
          break cash USDC ours 100 venue 100.000000001 @1
        snapshot 2 keys 3
          cleared position LIN @2
          avg LIN entry 3000 basis 3000 venue 3000
          break cash BTC ours 1 venue 0.99999998 @2
          cleared cash USDC @2
        "
    );
}

pub(crate) fn avg_differs_is_reported_not_broken() {
    let l = ledger(&[
        fill("e1", "PERP", Side::Buy, "1000", "50000", "0"),
        fill("e2", "PERP", Side::Buy, "1000", "40000", "0"),
    ]);
    let mut r = Recon::new(cfg(1));
    check(
        &mut r,
        &l,
        &snapshot(1, 1, &[("PERP", "2000", "45000")], &[]),
    );
    assert!(r.clean());
    expect!(
        r"
        snapshot 1 keys 1
          avg PERP entry 44444.444444444 basis 44444.444444444 venue 45000
        "
    );
}

pub(crate) fn empty_against_empty_is_nothing() {
    let l = ledger(&[]);
    let mut r = Recon::new(cfg(1));
    check(
        &mut r,
        &l,
        &snapshot(1, 1, &[("PERP", "0", "0")], &[("BTC", "0", "0")]),
    );
    assert!(r.clean());
    expect!(
        r"
        snapshot 1 keys 0
    "
    );
}
