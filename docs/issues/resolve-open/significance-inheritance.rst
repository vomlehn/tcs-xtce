* - ``significance-inheritance``
  - ``reject``
  - A meta-command with more than one ``DefaultSignificance`` on its
    chain of base meta-commands, its own included, is refused as
    unsupported, with those derived from it (`contradictory 74`_).
* -
  - ``override``
  - The nearest ``DefaultSignificance``, the command's own, else its
    nearest base's, overrides the others: ``default_significances``
    gives it alone. It was the default before 1.0, as
    ``default_significance`` read it; ``tcsxtce-0`` takes it. Source:
    the Element Description's Table 4-20.
* -
  - ``additive``
  - Every ``DefaultSignificance`` on the chain holds:
    ``default_significances`` gives each, the command's own first.
    Source: the specification's text (6.1.3.2.5), "MetaCommands will
    also inherit any Significance defined in the Base MetaCommand".
