33. .. _reading-incomplete-33:

    **A derived container's or meta-command's base's AncillaryData**
    (`incomplete 33`_). tcs-xtce follows the Element
    Description's Tables 4-19 and 4-20 (pp. 4-152 and 4-164): the
    AncillaryData of a container, a CommandContainerSet's container or a
    meta-command are its own, in document order, then its
    ``BaseContainer``'s or ``BaseMetaCommand``'s, then that one's base's,
    and so on, nearest first. Entries with the same name are all kept,
    in that order. ``Mission::ancillary_data`` gives them so, as do the
    C bridge's ``xtce_dyn_ancillary_count``, ``xtce_dyn_ancillary`` and
    ``xtce_dyn_ancillary_text``, the C++ wrapper and Python's
    ``Mission.ancillary_data``.

    Why no option: the specification and the schemas leave the point
    open, and the Element Description settles it, as `Where the Element
    Description settles a point`_ says.
