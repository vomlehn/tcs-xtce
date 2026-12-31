// Where the values a message's MatchCriteria compare are, among
// messages whose containers differ (incomplete 21): refused where a
// compared parameter isn't at one place in a base the containers all
// share; in each message's own container, tried in turn, as tcs-xtce 0
// read it; or only in such a shared base, refusing the document
// otherwise.
was(
    "message-match-layout",
    &["reject", "each-candidate", "shared-base"],
    &["each-candidate"],
)
