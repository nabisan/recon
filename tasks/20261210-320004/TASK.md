# Move to today's ledger and venue v0.3.1

- STATUS: OPEN
- PRIORITY: 60

recon pins ledger at d4fe4a7 and venue at b35b57a. Against today's ledger it
does not build: avg_entry and avg_basis return Result<Option<Px>, Error>
(src/recon.rs, two call sites). Decide what a position whose instrument is
not booked means for a check, then move both pins.
