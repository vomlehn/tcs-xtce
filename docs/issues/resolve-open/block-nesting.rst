* - ``block-nesting``
  - ``reject``
  - A ``BlockMetaCommand``'s step that names another
    ``BlockMetaCommand`` is refused as unsupported (`undefined 60`_).
    A block that reaches itself so is refused as a loop under every
    resolution.
* -
  - ``expand``
  - The step is replaced by that block's steps, in order. Source:
    tcs-xtce's own, as the schema says only that a step is "a
    MetaCommand with associated arguments".
