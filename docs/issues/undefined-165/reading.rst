165. .. _reading-undefined-165:

     **An XTCE 1.2 discrete lookup that no condition matches**
     (`undefined 165`_). tcs-xtce refuses as unsupported an XTCE 1.2
     ``DiscreteLookupList`` with no ``defaultValue`` (``--resolve-open
     v12-lookup-default:reject``, its only resolution for now; see `Reading
     XTCE 1.2`_). The reading that fails the decoding or encoding where no
     lookup holds can't be written in XTCE 1.3 and isn't available yet.

     No reading that supplies a value where no condition holds is
     offered, nor will be: XTCE 1.2's ``DiscreteLookupListType`` returns
     the value of the first condition that is true (XTCE 1.2 schema, line
     4514; 660.1-G-2, 3.4.5.4, p. 3-20), and no text gives a value for a
     list where none is, whether 0 or the first or last lookup's; XTCE
     1.3's required ``defaultValue`` (XTCE 1.3 schema, lines 4797 to 4799)
     fills that gap for 1.3 documents only. What follows from having no
     value (the decoding or encoding failing, the item marked invalid, or
     what depends on it skipped) stays open.
