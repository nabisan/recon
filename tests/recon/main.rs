mod common;
mod compare;
mod fill_gap;
mod own;
mod perturb;
mod stale;
mod state;

use compare::{
    avg_differs_is_reported_not_broken, empty_against_empty_is_nothing, missing_sides_are_zero,
    tolerance_per_asset_and_exact_qty,
};
use fill_gap::fill_gap_breaks_at_once_and_clears_when_clean;
use own::{same_inputs_same_findings, snapshot_of_the_ledger_never_differs};
use perturb::{one_key_off_breaks_on_the_nth_snapshot, venue_settles_before_the_event};
use stale::stale_snapshot_changes_nothing;
use state::{broken_since_the_first_mismatch, every_transition_for_confirm_one_two_three};

expect_test::main!(
    every_transition_for_confirm_one_two_three,
    broken_since_the_first_mismatch,
    missing_sides_are_zero,
    tolerance_per_asset_and_exact_qty,
    avg_differs_is_reported_not_broken,
    empty_against_empty_is_nothing,
    snapshot_of_the_ledger_never_differs,
    same_inputs_same_findings,
    one_key_off_breaks_on_the_nth_snapshot,
    venue_settles_before_the_event,
    fill_gap_breaks_at_once_and_clears_when_clean,
    stale_snapshot_changes_nothing,
);
