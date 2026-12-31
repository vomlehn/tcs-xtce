// A CustomStream whose pcmType isn't NRZL or whose inverted is true
// (undefined 187; the user, Q-349-1): XTCE doesn't say whether they
// describe the stream's input, before its DecodingAlgorithm, or its
// output, and no reading has yet been found reasonable, so refused, the
// only resolution. tcs-xtce 0 ignored them, passing the bytes to the
// DecodingAlgorithm as they came, which no reading gives, so tcsxtce-0
// refuses too.
issue("custom-stream-line-code", &["reject"])
