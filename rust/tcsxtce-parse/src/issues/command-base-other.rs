// A CommandContainer of a meta-command with a BaseMetaCommand that
// extends a container of a CommandContainerSet or of telemetry rather
// than its BaseMetaCommand's (contradictory 80): refused, or the
// container it names taken as its only base. One that extends another
// meta-command's container is refused under both.
issue("command-base-other", &["reject", "named"])
