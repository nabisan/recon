use std::collections::BTreeMap;

use ledger::{Applied, Book, Entry, Ledger};
use recon::{Checked, Config, Finding, Recon};
use time_ns::Time;
use venue::{
    AccountEvent, Amount, ClientOrderId, ExecId, Fill, Funds, Instrument, InstrumentId,
    InstrumentKind, Liquidity, Margin, Pos, Px, Qty, Right, Side, Snapshot, Symbol, Text, Ts,
    Value, VenueId,
};

pub(crate) const MINUTE: i64 = 60_000_000_000;

pub(crate) fn sym(s: &str) -> Symbol {
    Symbol::new(s).expect("symbol")
}

pub(crate) fn id(s: &str) -> InstrumentId {
    InstrumentId {
        venue: VenueId(1),
        symbol: sym(s),
    }
}

pub(crate) fn ts(minute: i64) -> Ts {
    let at = Time::from_unix_ns(1_800_000_000_000_000_000 + minute * MINUTE);
    Ts {
        venue: Some(at),
        recv: at,
    }
}

pub(crate) fn instrument(name: &str, value: Value, margin: Margin, settle: &str) -> Entry {
    let kind = match margin {
        Margin::Variation => InstrumentKind::Perp,
        Margin::Premium => InstrumentKind::Option {
            strike: Px::lit("50000"),
            right: Right::Call,
        },
    };
    Entry::Instrument(Instrument {
        id: id(name),
        kind,
        tick: Px::lit("0.0001"),
        lot: Qty::lit("0.1"),
        min_qty: Qty::lit("0.1"),
        value,
        margin,
        base: sym("BTC"),
        quote: sym("USD"),
        settle: sym(settle),
        expiry: None,
    })
}

pub(crate) fn instruments() -> Vec<Entry> {
    vec![
        instrument(
            "PERP",
            Value::Inverse(Amount::lit("1")),
            Margin::Variation,
            "BTC",
        ),
        instrument(
            "LIN",
            Value::Linear(Amount::lit("1")),
            Margin::Variation,
            "USDC",
        ),
        instrument(
            "OPT",
            Value::Linear(Amount::lit("1")),
            Margin::Premium,
            "BTC",
        ),
    ]
}

pub(crate) fn settle_of(name: &str) -> &'static str {
    if name == "LIN" { "USDC" } else { "BTC" }
}

pub(crate) fn fill(exec: &str, name: &str, side: Side, qty: &str, px: &str, fee: &str) -> Entry {
    Entry::Fill(Fill {
        instrument: id(name),
        side,
        voi: None,
        exec: ExecId::new(exec).expect("exec id"),
        px: Px::lit(px),
        qty: Qty::lit(qty),
        fee: Amount::lit(fee),
        fee_asset: sym(settle_of(name)),
        liquidity: Liquidity::Taker,
        ts: ts(0),
    })
}

pub(crate) fn text(s: &str) -> Text {
    Text::new(s).expect("text")
}

pub(crate) fn transfer(ev: &str, asset: &str, amount: &str) -> Entry {
    Entry::Account(AccountEvent::Transfer {
        id: text(ev),
        asset: sym(asset),
        amount: Amount::lit(amount),
        ts: ts(0),
    })
}

pub(crate) fn settlement(ev: &str, asset: &str, prices: &[(&str, &str)]) -> Entry {
    Entry::Account(AccountEvent::Settlement {
        id: text(ev),
        asset: sym(asset),
        prices: prices.iter().map(|(n, p)| (id(n), Px::lit(p))).collect(),
        ts: ts(0),
    })
}

pub(crate) fn funding(ev: &str, name: &str, amount: &str) -> Entry {
    Entry::Account(AccountEvent::Funding {
        id: text(ev),
        instrument: id(name),
        amount: Amount::lit(amount),
        asset: sym(settle_of(name)),
        ts: ts(0),
    })
}

pub(crate) fn book(l: &mut Ledger, e: &Entry) {
    let mut out = Vec::new();
    assert_eq!(l.apply(e, &mut out), Ok(Applied::Booked), "{e:?}");
}

pub(crate) fn ledger(entries: &[Entry]) -> Ledger {
    let mut l = Ledger::new();
    for e in instruments().iter().chain(entries) {
        book(&mut l, e);
    }
    l
}

pub(crate) fn mirror(l: &Ledger, snap: u64, minute: i64) -> Snapshot {
    let zero = Amount::from_raw(0);
    let mut funds: BTreeMap<Symbol, Funds> = BTreeMap::new();
    let blank = |asset| Funds {
        asset,
        cash: zero,
        unsettled: zero,
    };
    for (asset, amount) in l.balances(Book::Cash) {
        funds.entry(asset).or_insert_with(|| blank(asset)).cash = amount;
    }
    for (asset, amount) in l.balances(Book::Unsettled) {
        funds.entry(asset).or_insert_with(|| blank(asset)).unsettled = amount;
    }
    let balances = funds.into_values().collect();
    Snapshot {
        id: snap,
        ts: ts(minute),
        positions: l
            .positions()
            .map(|(instrument, p)| Pos {
                instrument,
                qty: p.qty,
                avg_px: l.avg_entry(instrument).expect("avg"),
            })
            .collect(),
        balances,
    }
}

pub(crate) fn snapshot(
    snap: u64,
    minute: i64,
    pos: &[(&str, &str, &str)],
    funds: &[(&str, &str, &str)],
) -> Snapshot {
    Snapshot {
        id: snap,
        ts: ts(minute),
        positions: pos
            .iter()
            .map(|(n, q, p)| Pos {
                instrument: id(n),
                qty: Qty::lit(q),
                avg_px: Px::lit(p),
            })
            .collect(),
        balances: funds
            .iter()
            .map(|(a, c, u)| Funds {
                asset: sym(a),
                cash: Amount::lit(c),
                unsettled: Amount::lit(u),
            })
            .collect(),
    }
}

pub(crate) fn cfg(confirm: u32) -> Config {
    Config {
        confirm,
        tolerance: Vec::new(),
    }
}

pub(crate) fn coid(n: u64) -> ClientOrderId {
    ClientOrderId(n)
}

pub(crate) fn num(x: Amount) -> String {
    let s = x.to_string();
    let s = s.trim_end_matches('0');
    s.strip_suffix('.').unwrap_or(s).to_owned()
}

fn minute(at: Time) -> i64 {
    (at.unix_ns() - 1_800_000_000_000_000_000) / MINUTE
}

pub(crate) fn line(f: &Finding) -> String {
    let px = |p: Option<Px>| p.map_or("-".to_owned(), num);
    match f {
        Finding::Suspect(d) => format!(
            "suspect {} ours {} venue {} @{}",
            d.key,
            num(d.ours),
            num(d.venue),
            minute(d.at)
        ),
        Finding::Break(d) => format!(
            "break {} ours {} venue {} @{}",
            d.key,
            num(d.ours),
            num(d.venue),
            minute(d.at)
        ),
        Finding::Cleared { key, at } => format!("cleared {key} @{}", minute(*at)),
        Finding::Avg {
            instrument,
            entry,
            basis,
            venue,
        } => format!(
            "avg {instrument} entry {} basis {} venue {}",
            px(*entry),
            px(*basis),
            num(*venue)
        ),
    }
}

pub(crate) fn check(r: &mut Recon, l: &Ledger, s: &Snapshot) {
    let mut out = Vec::new();
    match r.check(l, s, &mut out) {
        Checked::Compared { id, keys } => println!("snapshot {id} keys {keys}"),
        Checked::Stale { id, last } => println!("snapshot {id} stale after {last}"),
    }
    for f in &out {
        println!("  {}", line(f));
    }
}
