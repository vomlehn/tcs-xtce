// A checksum field split into ParameterSegmentRefEntry segments
// (undefined 83): refused, or its bits end at the first segment.
issue("segmented-check", &["reject", "first-segment"])
