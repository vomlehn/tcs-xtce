// What an uncalibrated integer type's signed does where it disagrees
// with its encoding (contradictory 54): nothing, the value being the
// encoding's, as the schema says and tcs-xtce 0 did; refused; or the
// bits read as the type's sign says. One of REJECT_NOT_DEFAULT.
was(
    "signed-encoding",
    &["keep-raw", "reject", "wrap"],
    &["keep-raw"],
)
