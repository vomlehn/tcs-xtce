// Which of an alarm's contexts gives its level (contradictory 82):
// refused where the readings may differ; the first whose criteria
// hold, as tcs-xtce 0 read it; the most severe of all that hold; or
// the first that raises a level, going on to the default.
was(
    "context-alarms",
    &["reject", "first-active", "most-severe", "fall-through"],
    &["first-active"],
)
