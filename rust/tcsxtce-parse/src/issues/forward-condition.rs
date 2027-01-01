// A telemetry criterion or IncludeCondition on a value the packet
// decodes after it (contradictory 79): refused, the one reading; a
// history reading, the parameter's value from the last packet that held
// it, is planned for an IncludeCondition. An IndirectParameterRefEntry
// and a lookup's criteria have no other reasonable reading. A derived
// container's criteria on its own entries (contradictory 17) are tested
// once the entries are decoded, with no option; a command's
// IncludeCondition on a later argument is forward-argument-condition.
issue("forward-condition", &["reject"])
