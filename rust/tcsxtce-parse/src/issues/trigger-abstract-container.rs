// An OnContainerUpdateTrigger naming a container that others derive
// from (ambiguous 105): refused where a packet of a derived container
// would trigger it; triggered by every container derived from it, as
// tcs-xtce 0 read it; or only by that container itself.
was(
    "trigger-abstract-container",
    &["reject", "derived-too", "exact"],
    &["derived-too"],
)
