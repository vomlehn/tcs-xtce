// The level a CustomAlarm raises, its algorithm returning a boolean
// (undefined 42): refused, or the level the application's hook
// returns, 0 to 5, as tcs-xtce 0 read it.
was(
    "custom-alarm-level",
    &["reject", "hook-level"],
    &["hook-level"],
)
