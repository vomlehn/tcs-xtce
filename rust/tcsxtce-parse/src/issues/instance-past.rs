// A ParameterInstanceRef's negative instance (undefined 90), an
// earlier value of the parameter in the same packet: refused where the
// readings pick different values; counted back from the latest value
// decoded, as tcs-xtce 0 read it; or counted back from instance 0,
// wherever instance-zero puts it. A history of values across packets
// is planned.
was(
    "instance-past",
    &["reject", "from-latest", "from-instance-zero"],
    &["from-latest"],
)
