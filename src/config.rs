use venue::{Amount, Symbol};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub confirm: u32,
    pub tolerance: Vec<(Symbol, Amount)>,
}

impl Config {
    pub(crate) fn tolerance(&self, asset: Symbol) -> Amount {
        self.tolerance
            .iter()
            .find(|(a, _)| *a == asset)
            .map_or(Amount::from_raw(0), |&(_, t)| t)
    }
}
