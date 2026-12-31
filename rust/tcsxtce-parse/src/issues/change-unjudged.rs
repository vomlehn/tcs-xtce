// What level a change alarm gives a sample between those judged under
// change-sample-span:decimate (incomplete 19): refused, normal,
// no level at all, or the level last reported.
issue(
    "change-unjudged",
    &["reject", "normal", "no-level", "carry-previous"],
)
