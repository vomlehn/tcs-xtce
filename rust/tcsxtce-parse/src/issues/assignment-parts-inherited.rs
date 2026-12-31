// Parts of one argument assigned in more than one meta-command of an
// inheritance chain, or the argument whole in one and by parts in
// another (undefined 174; the user, 2026-12-26): refused, as tcs-xtce 0
// refused it as not yet supported; each part from the nearest
// meta-command that assigns it; or a derived meta-command's
// assignments to the argument replacing every one of its bases'.
issue(
    "assignment-parts-inherited",
    &["reject", "merge-parts", "derived-replaces-argument"],
)
