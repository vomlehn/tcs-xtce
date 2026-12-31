// A CommandContainer of a meta-command with a BaseMetaCommand that
// extends a container other than its BaseMetaCommand's (contradictory
// 80): refused, or the container it names taken as its only base.
issue("command-base-other", &["reject", "named"])
