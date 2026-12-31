// A container's DefaultRateInStream or RateInStream whose
// minimumValue is above its maximumValue (incomplete 39), as the
// Element Description's own example has: refused, the only reading, as
// every rate would be both too low and too high (the user, 2026-12-22,
// suite Q202). tcs-xtce 0 ignored the rates, which no reading gives,
// so tcsxtce-0 refuses it too.
issue("rate-bounds-order", &["reject"])
