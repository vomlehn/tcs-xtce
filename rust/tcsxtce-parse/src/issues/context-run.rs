// A context's run of alarm samples while another context applies
// (undefined 89), which arises only under a count of each context's
// samples apart, alarm-context-count:count-per-context, not built
// yet: refused there, the run paused, or started again. pause and
// reset are in NOT_BUILT until then.
issue("context-run", &["reject", "pause", "reset"])
