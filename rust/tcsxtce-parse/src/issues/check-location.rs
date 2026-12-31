// A container's error check with no parameterRef, so that nothing says
// which field holds its value (undefined 104): refused, or the packet
// read and written without the check, with a warning, as the XTCE 1.3
// schema's note on implementations that don't place a check through
// XTCE allows. tcs-xtce 0 dropped the check without a warning; its pin
// drops it with one.
was("check-location", &["reject", "ignore"], &["ignore"])
