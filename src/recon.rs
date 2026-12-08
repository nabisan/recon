use std::collections::BTreeMap;

use fixed::Fixed;
use ledger::Ledger;
use time_ns::Time;
use venue::{ClientOrderId, Qty, Snapshot};

use crate::compare::{Compare, Row};
use crate::config::Config;
use crate::finding::{Diff, Finding};
use crate::key::Key;
use crate::state::{Change, State};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Checked {
    Compared { id: u64, keys: usize },
    Stale { id: u64, last: u64 },
}

#[derive(Debug)]
pub struct Recon {
    cfg: Config,
    keys: BTreeMap<Key, State>,
    last: Option<u64>,
    cmp: Compare,
    open: Vec<Key>,
}

impl Recon {
    pub fn new(cfg: Config) -> Recon {
        assert!(cfg.confirm >= 1, "Config::confirm must be at least 1");
        Recon {
            cfg,
            keys: BTreeMap::new(),
            last: None,
            cmp: Compare::default(),
            open: Vec::new(),
        }
    }

    pub fn state(&self, key: Key) -> State {
        self.keys.get(&key).copied().unwrap_or(State::Clean)
    }

    pub fn clean(&self) -> bool {
        self.keys.is_empty()
    }

    pub fn broken(&self) -> impl Iterator<Item = Key> + '_ {
        self.keys
            .iter()
            .filter(|(_, s)| matches!(s, State::Broken { .. }))
            .map(|(&k, _)| k)
    }

    pub fn check(&mut self, ledger: &Ledger, snap: &Snapshot, out: &mut Vec<Finding>) -> Checked {
        out.clear();
        if let Some(last) = self.last
            && snap.id <= last
        {
            return Checked::Stale { id: snap.id, last };
        }
        self.last = Some(snap.id);
        let at = snap.ts.venue.unwrap_or(snap.ts.recv);
        self.cmp.run(ledger, snap, &self.cfg);
        self.open.clear();
        self.open.extend(
            self.keys
                .keys()
                .filter(|k| !matches!(k, Key::Fills(_)))
                .copied(),
        );
        let zero = Fixed::from_raw(0);
        let (mut at_row, mut at_open) = (0, 0);
        while at_row < self.cmp.rows.len() || at_open < self.open.len() {
            let row = self.cmp.rows.get(at_row).copied();
            let open = self.open.get(at_open).copied();
            let row = match (row, open) {
                (Some(r), Some(k)) if k < r.key => {
                    at_open += 1;
                    Row {
                        key: k,
                        ours: zero,
                        venue: zero,
                        differ: false,
                    }
                }
                (Some(r), Some(k)) => {
                    at_row += 1;
                    if k == r.key {
                        at_open += 1;
                    }
                    r
                }
                (Some(r), None) => {
                    at_row += 1;
                    r
                }
                (None, Some(k)) => {
                    at_open += 1;
                    Row {
                        key: k,
                        ours: zero,
                        venue: zero,
                        differ: false,
                    }
                }
                (None, None) => break,
            };
            self.step(row, at, out);
            if let Key::Position(instrument) = row.key
                && !row.differ
                && let Some(venue) = self.cmp.venue_avg(instrument)
            {
                out.push(Finding::Avg {
                    instrument,
                    entry: ledger.avg_entry(instrument),
                    basis: ledger.avg_basis(instrument),
                    venue,
                });
            }
        }
        if self.keys.keys().all(|k| matches!(k, Key::Fills(_))) {
            for (key, _) in std::mem::take(&mut self.keys) {
                out.push(Finding::Cleared { key, at });
            }
        }
        Checked::Compared {
            id: snap.id,
            keys: self.cmp.rows.len(),
        }
    }

    pub fn fill_gap(
        &mut self,
        coid: ClientOrderId,
        venue: Qty,
        ours: Qty,
        at: Time,
        out: &mut Vec<Finding>,
    ) {
        out.clear();
        let key = Key::Fills(coid);
        if let Some(State::Broken { .. }) = self.keys.get(&key) {
            return;
        }
        self.keys.insert(key, State::Broken { since: at });
        out.push(Finding::Break(Diff {
            key,
            ours,
            venue,
            at,
        }));
    }

    fn step(&mut self, r: Row, at: Time, out: &mut Vec<Finding>) {
        let (next, change) = self.state(r.key).step(r.differ, self.cfg.confirm, at);
        if next == State::Clean {
            self.keys.remove(&r.key);
        } else {
            self.keys.insert(r.key, next);
        }
        let diff = Diff {
            key: r.key,
            ours: r.ours,
            venue: r.venue,
            at,
        };
        match change {
            Some(Change::Suspect) => out.push(Finding::Suspect(diff)),
            Some(Change::Break) => out.push(Finding::Break(diff)),
            Some(Change::Cleared) => out.push(Finding::Cleared { key: r.key, at }),
            None => {}
        }
    }
}
