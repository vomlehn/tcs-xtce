// A BlockMetaCommand's step that names another BlockMetaCommand
// (undefined 60): refused, or the step replaced by that block's
// steps.
issue("block-nesting", &["reject", "expand"])
