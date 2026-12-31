// An OnPeriodicRateTrigger whose fireRateInSeconds is 0, negative,
// NaN or INF (incomplete 38), which xs:double allows and nothing gives
// a meaning: refused, the only reading (the user, 2026-12-22, suite
// Q141). tcs-xtce 0 ignored periodic triggers, which no reading gives,
// so tcsxtce-0 refuses it too.
issue("periodic-rate-value", &["reject"])
