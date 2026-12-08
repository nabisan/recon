## Unreleased

## Release v0.1.0

- Initial release: `Recon::check(ledger, snapshot)` over positions, Cash
  and Unsettled per asset with a per-asset tolerance, per-key `State`
  (`Clean`, `Suspect`, `Broken`) debounced over `Config::confirm`
  snapshots, `fill_gap` breaking at once, `Finding::Avg` beside matching
  positions, and `Stale` by snapshot id.
