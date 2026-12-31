// Two or more of a PolynomialCalibrator's Terms with one exponent
// (contradictory 86): refused; accumulated, every one counted so that
// their coefficients add, as tcs-xtce 0 and space_packet_parser read
// it; or overridden, a later one replacing an earlier one, as Yamcs
// and COSMOS read it. A term's power is always its exponent.
was(
    "polynomial-terms",
    &["reject", "accumulate", "override"],
    &["accumulate"],
)
