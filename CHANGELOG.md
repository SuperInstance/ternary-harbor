# Changelog

## 0.2.0

- `assist_move` moves the load with the agent; before, it was dropped. A transfer to a berth under maintenance no longer loses load.
- An agent can no longer be docked or queued twice.
- Requests look at every empty berth, and a reservation is used by its owner.
- Positive requests keep their order of arrival.
- `Harbor::new` returns `Result`; totals are `u64`. A full berth count over 65536 is refused.
- Includes the earlier unreleased fixes to failed moves and load overflow.

## 0.1.0

First release.
