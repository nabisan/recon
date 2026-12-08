# Testnet tolerance per asset

- STATUS: OPEN
- PRIORITY: 70

Once venue_deribit maps the transaction log and the snapshot, replay the
probe account into a Ledger, take a Snapshot after the next settlement and
record the measured Cash and Unsettled drift per asset here. That drift
sets Config::tolerance.
