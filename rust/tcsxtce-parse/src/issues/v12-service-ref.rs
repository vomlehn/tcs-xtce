// An XTCE 1.2 ServiceRef whose text names another service than its
// serviceRef attribute, which 1.3 keeps alone (see docs/xtce-version-
// differences.rst, 1213-175): refused, or the attribute's service, the
// text dropped. A matching text is read under both.
issue("v12-service-ref", &["reject", "attribute-wins"])
