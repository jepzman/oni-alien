# Changelog

The system's releases: the back office and the tills are released together, with one version (Book 4,
chapter 12). Each entry says what changed for the shop, then what a deployment needs. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow [Semantic Versioning](https://semver.org/):
while the version starts with 0, a change of the middle number may break compatibility.

<!-- ANCHOR: entry -->
## [Unreleased]

## [0.2.0] - 2026-12-22

The first release of the whole system, after Book 4's Parts I to III.

### For the shop
- Tills keep selling without the network, and send their sales when it's back (the outbox).
- Price changes and new products reach the tills by themselves, including prices scheduled for later.
- Sales the back office can't accept go to a review list instead of disappearing.
- The back office shows each till's version, clock, waiting sales and crash reports.
- Sales can be sent on as electronic invoices (an illustrative format, until the BIR's is confirmed).
- The till builds for Android tablets (not yet tried on a device).

### For deployment
- Deploy the back office first: migrations 0011 to 0015 run on start (or `back-office migrate`).
- Then update the tills. Tills from 0.1.0 keep working until the minimum till version is raised.
- Raise it once every till reports 0.2.0: `back-office min-till-version 0.2.0`.

## [0.1.0] - 2026-12-15

The till (Book 2) and the back office (Book 3), released separately.
<!-- ANCHOR_END: entry -->
