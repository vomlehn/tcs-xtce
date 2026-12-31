// Under context-alarms:fall-through, an in-limits sample while a
// context whose criteria hold has raised the alarm and waits for its
// own minConformance samples in limits (incomplete 34): refused where
// such a context has a minConformance above 1 and another definition
// follows it; the sample falls through on its own level, as every
// sample does; or the context, its alarm still raised, judges it.
issue("context-held-alarm", &["reject", "sample", "alarm-state"])
