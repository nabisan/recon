use std::fmt;

use venue::{ClientOrderId, InstrumentId, Symbol};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Key {
    Position(InstrumentId),
    Cash(Symbol),
    Unsettled(Symbol),
    Fills(ClientOrderId),
}

impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Key::Position(i) => write!(f, "position {i}"),
            Key::Cash(a) => write!(f, "cash {a}"),
            Key::Unsettled(a) => write!(f, "unsettled {a}"),
            Key::Fills(c) => write!(f, "fills {c}"),
        }
    }
}
