use std::cmp::Ordering;

use fixed::Fixed;
use ledger::{Book, Ledger};
use venue::{Funds, InstrumentId, Pos, Px, Snapshot};

use crate::config::Config;
use crate::key::Key;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Row {
    pub(crate) key: Key,
    pub(crate) ours: Fixed<9>,
    pub(crate) venue: Fixed<9>,
    pub(crate) differ: bool,
}

#[derive(Debug, Default)]
pub(crate) struct Compare {
    pub(crate) rows: Vec<Row>,
    pos: Vec<Pos>,
    funds: Vec<Funds>,
}

fn merge<K: Ord + Copy>(
    ours: impl Iterator<Item = (K, Fixed<9>)>,
    venue: impl Iterator<Item = (K, Fixed<9>)>,
    mut emit: impl FnMut(K, Fixed<9>, Fixed<9>),
) {
    let zero = Fixed::from_raw(0);
    let (mut left, mut right) = (ours.peekable(), venue.peekable());
    loop {
        let next = match (left.peek().copied(), right.peek().copied()) {
            (None, None) => return,
            (Some((key, mine)), None) => {
                left.next();
                (key, mine, zero)
            }
            (None, Some((key, theirs))) => {
                right.next();
                (key, zero, theirs)
            }
            (Some((lk, mine)), Some((rk, theirs))) => match lk.cmp(&rk) {
                Ordering::Less => {
                    left.next();
                    (lk, mine, zero)
                }
                Ordering::Greater => {
                    right.next();
                    (rk, zero, theirs)
                }
                Ordering::Equal => {
                    left.next();
                    right.next();
                    (lk, mine, theirs)
                }
            },
        };
        emit(next.0, next.1, next.2);
    }
}

impl Compare {
    pub(crate) fn run(&mut self, ledger: &Ledger, snap: &Snapshot, cfg: &Config) {
        self.rows.clear();
        self.pos.clear();
        self.pos
            .extend(snap.positions.iter().filter(|p| !p.qty.is_zero()));
        self.pos.sort_unstable_by_key(|p| p.instrument);
        assert!(
            self.pos
                .windows(2)
                .all(|w| w[0].instrument != w[1].instrument),
            "snapshot {} lists an instrument twice",
            snap.id
        );
        self.funds.clear();
        self.funds.extend(snap.balances.iter().copied());
        self.funds.sort_unstable_by_key(|f| f.asset);
        assert!(
            self.funds.windows(2).all(|w| w[0].asset != w[1].asset),
            "snapshot {} lists an asset twice",
            snap.id
        );
        let rows = &mut self.rows;
        merge(
            ledger
                .positions()
                .filter(|(_, p)| !p.is_flat())
                .map(|(i, p)| (i, p.qty)),
            self.pos.iter().map(|p| (p.instrument, p.qty)),
            |id, mine, theirs| {
                rows.push(Row {
                    key: Key::Position(id),
                    ours: mine,
                    venue: theirs,
                    differ: mine != theirs,
                });
            },
        );
        for (book, key) in [
            (Book::Cash, Key::Cash as fn(_) -> Key),
            (Book::Unsettled, Key::Unsettled),
        ] {
            merge(
                ledger.balances(book),
                self.funds.iter().map(|f| match book {
                    Book::Cash => (f.asset, f.cash),
                    _ => (f.asset, f.unsettled),
                }),
                |asset, mine, theirs| {
                    if mine.is_zero() && theirs.is_zero() {
                        return;
                    }
                    let tol = cfg.tolerance(asset);
                    let differ = mine
                        .checked_sub(theirs)
                        .and_then(Fixed::checked_abs)
                        .is_none_or(|d| d > tol);
                    rows.push(Row {
                        key: key(asset),
                        ours: mine,
                        venue: theirs,
                        differ,
                    });
                },
            );
        }
    }

    pub(crate) fn venue_avg(&self, i: InstrumentId) -> Option<Px> {
        self.pos
            .binary_search_by_key(&i, |p| p.instrument)
            .ok()
            .map(|n| self.pos[n].avg_px)
    }
}
