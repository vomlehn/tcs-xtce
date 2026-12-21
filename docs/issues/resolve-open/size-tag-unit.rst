* - ``size-tag-unit``
  - ``reject``
  - A string with a ``LeadingSize``, in any character set, is refused
    as unsupported, as a tag counting bytes, one counting bits and one
    counting characters differ in every one (`undefined 12`_).
* -
  - ``bytes``
  - The size tag counts the string's bytes, those of a byte order mark
    among them. It was the default before 1.0; ``tcsxtce-0`` takes it.
    Source: tcs-xtce's own.
* -
  - ``bits``
  - The size tag counts the string's bits, those of a byte order mark
    among them; decoding fails with ``InvalidValue`` where it isn't
    whole bytes.
* -
  - ``characters``
  - The size tag counts the string's characters, a byte order mark not
    among them, as it is no character of the text; a character of two
    UTF-16 code units counts once.
