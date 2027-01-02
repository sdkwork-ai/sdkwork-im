# IM Capacity Evidence

These files record reproducible capacity probes for the game chat / in-game
communication solution.

## 2027-01-02 — Data channel fanout, 100,000 links

- Probe: `crates/sdkwork-im-data-transfer/examples/massive_player_load.rs`
- Command: `cargo run --release -p sdkwork-im-data-transfer --example massive_player_load -- 100000 10`
- Result: `2027-01-02-data-channel-100k-links.json`
- Topology caveat: this measures the single-node in-process fanout engine
  (100,000 connected links subscribed to one broadcast channel, 10 realtime
  frames fully delivered, 0 stalled/dropped, publish p95 ~49 ms). It does not
  substitute for a multi-node network/CPU load test against deployed gateway
  pods; cluster replication and snapshot persistence are covered by functional
  regression tests (`cluster_events_replicate_channel_members_messages_and_cursors_between_nodes`,
  `snapshot_store_restores_channels_messages_and_cursors_after_restart`).
