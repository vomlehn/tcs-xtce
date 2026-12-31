// How a fixed frame stream's Verify and Check states go to Lock
// (ambiguous 10): refused where checkToLockGoodFrames is above 1,
// the only place the readings differ (the user, 2026-12-23, Q282);
// or, as tcs-xtce 0 read Check, that many good markers in a row, a
// miss in Verify or Check going back to Search. Verify counts only
// its own markers, after Search's (the user, 2026-12-30,
// Q-frames-1), where tcs-xtce 0 counted Search's too.
was("sync-check", &["reject", "consecutive"], &["consecutive"])
