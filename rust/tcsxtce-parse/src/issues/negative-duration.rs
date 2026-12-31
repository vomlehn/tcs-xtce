// A negative TransmissionConstraint timeOut or
// ParameterToSuspendAlarmsOn suspenseTime (incomplete 37), which
// xs:duration allows and nothing gives a meaning: refused, the only
// reading (the user, 2026-12-22, suite Q160). tcs-xtce 0 took it as
// given, which no reading gives, so tcsxtce-0 refuses it too.
issue("negative-duration", &["reject"])
