use fixed::Fixed;
use time_ns::Time;
use venue::{InstrumentId, Px};

use crate::key::Key;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Diff {
    pub key: Key,
    pub ours: Fixed<9>,
    pub venue: Fixed<9>,
    pub at: Time,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finding {
    Suspect(Diff),
    Break(Diff),
    Cleared {
        key: Key,
        at: Time,
    },
    Avg {
        instrument: InstrumentId,
        entry: Option<Px>,
        basis: Option<Px>,
        venue: Px,
    },
}
