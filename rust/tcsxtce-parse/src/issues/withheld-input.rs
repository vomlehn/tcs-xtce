// What an algorithm does with an input withheld under
// --resolve-open validity-effect:withhold or withhold-calibration
// (undefined 119): refused where one may be; run without it, as when
// a packet doesn't hold it; or not run.
issue("withheld-input", &["reject", "absent", "skip"])
