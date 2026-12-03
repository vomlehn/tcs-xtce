"""The error tcsxtce_parse raises, reading, writing or digesting XTCE, for
XTCE it cannot read or write.
"""

from __future__ import annotations


class XtceError(ValueError):
    """Raised for malformed or schema-invalid XTCE input or output."""

    def __init__(self, message: str, line: int = 0) -> None:
        super().__init__(f"{line}: {message}" if line else message)
        self.message = message
        self.line = line
