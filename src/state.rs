use time_ns::Time;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Clean,
    Suspect { seen: u32, first: Time },
    Broken { since: Time },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Change {
    Suspect,
    Break,
    Cleared,
}

impl State {
    pub(crate) fn step(self, differ: bool, confirm: u32, at: Time) -> (State, Option<Change>) {
        match (self, differ) {
            (State::Clean | State::Suspect { .. }, false) => (State::Clean, None),
            (State::Clean, true) if confirm == 1 => {
                (State::Broken { since: at }, Some(Change::Break))
            }
            (State::Clean, true) => (State::Suspect { seen: 1, first: at }, Some(Change::Suspect)),
            (State::Suspect { seen, first }, true) if seen + 1 >= confirm => {
                (State::Broken { since: first }, Some(Change::Break))
            }
            (State::Suspect { seen, first }, true) => (
                State::Suspect {
                    seen: seen + 1,
                    first,
                },
                None,
            ),
            (State::Broken { .. }, false) => (State::Clean, Some(Change::Cleared)),
            (s @ State::Broken { .. }, true) => (s, None),
        }
    }
}
