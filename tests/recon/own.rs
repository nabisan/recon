use ledger::{Entry, Ledger};
use recon::{Finding, Recon};
use venue::{Amount, Side};

use crate::common::{book, cfg, fill, funding, ledger, mirror, settlement, transfer};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: u64) -> i64 {
        i64::try_from(self.next() % n).expect("small")
    }
}

fn fixed(raw: i64) -> String {
    Amount::from_raw(raw).to_string()
}

fn random_entry(r: &mut Rng, n: usize) -> Entry {
    let exec = format!("e{n}");
    let side = if r.below(2) == 0 {
        Side::Buy
    } else {
        Side::Sell
    };
    let fee = fixed(r.below(2001) - 1000);
    match r.below(20) {
        0..=6 => {
            let q = (1 + r.below(20)) * 10;
            let px = fixed((30_000 + r.below(40_000)) * 1_000_000_000);
            fill(&exec, "PERP", side, &q.to_string(), &px, &fee)
        }
        7..=12 => {
            let q = fixed((1 + r.below(50)) * 1_000_000);
            let px = fixed((1_000 + r.below(4_000)) * 1_000_000_000);
            fill(&exec, "LIN", side, &q, &px, &fee)
        }
        13..=16 => {
            let q = fixed((1 + r.below(10)) * 100_000_000);
            let px = fixed((1 + r.below(900)) * 100_000);
            fill(&exec, "OPT", side, &q, &px, &fee)
        }
        17 => funding(&format!("f{n}"), "PERP", &fixed(r.below(201) - 100)),
        18 => transfer(
            &format!("x{n}"),
            if r.below(2) == 0 { "BTC" } else { "USDC" },
            &fixed(r.below(1_000_000_000_000)),
        ),
        _ => {
            let s = fixed((30_000 + r.below(40_000)) * 1_000_000_000);
            if r.below(2) == 0 {
                settlement(&format!("s{n}"), "BTC", &[("PERP", &s)])
            } else {
                settlement(&format!("u{n}"), "USDC", &[("LIN", "2500.5")])
            }
        }
    }
}

fn stream(seed: u64) -> Vec<Finding> {
    let mut r = Rng(seed);
    let mut l: Ledger = ledger(&[]);
    let mut recon = Recon::new(cfg(2));
    let mut out = Vec::new();
    let mut all = Vec::new();
    for n in 0..2_000 {
        book(&mut l, &random_entry(&mut r, n));
        if n % 10 == 9 {
            let id = u64::try_from(n).expect("small");
            recon.check(&l, &mirror(&l, id, 0), &mut out);
            for f in &out {
                assert!(
                    matches!(f, Finding::Avg { .. }),
                    "seed {seed} entry {n}: {f:?}"
                );
            }
            all.extend_from_slice(&out);
        }
    }
    assert!(recon.clean());
    all
}

pub(crate) fn snapshot_of_the_ledger_never_differs() {
    for seed in 1..=10_u64 {
        stream(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15));
    }
}

pub(crate) fn same_inputs_same_findings() {
    assert_eq!(stream(7), stream(7));
}
