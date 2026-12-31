// An Interlock's verificationProgressPercentage with a stage other than
// queued or executing (contradictory 67): refused, or taken with a
// warning, as tcs-xtce 0 read it.
was("progress-stage", &["reject", "as-given"], &["as-given"])
