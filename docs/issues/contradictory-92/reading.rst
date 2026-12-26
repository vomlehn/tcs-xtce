92. .. _reading-contradictory-92:

    **A one-character name before an index or a member in a reference**
    (`contradictory 92`_). tcs-xtce follows the type's description: a
    reference such as ``T[2]``, ``T.m``, ``T[2].m`` or ``T[2][3]`` is
    valid, as one with a longer name is, and checking a document against
    the schema, which libxml2 does, accepts it. A reference the pattern
    refuses for any other reason, such as ``T[x]`` or ``a:b``, is
    refused.

    Why no option: by the user's decision of 2026-12-25. The usual
    default, refusing the input that relies on the point, would refuse a
    reference to a member of any parameter whose name is one character
    long, which the description plainly allows; the user chose to follow
    the description alone, as libxml2 does.
