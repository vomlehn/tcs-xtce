141. .. _reading-undefined-141:

     **How a check digit's decimal digits are held**
     (`undefined 141`_). tcs-xtce refuses a ``Checksum`` named ``luhn``,
     ``verhoeff`` or ``damm`` as unsupported (``--resolve-open
     check-digit:reject``, its only resolution), with no reading: the
     published descriptions of the three algorithms work on decimal
     digits, and no published standard or reference implementation that
     tcs-xtce knows of says how they are held in binary data. tcs-xtce 0
     took one digit from every 4 bits; ``check-digit:tcsxtce-0`` and
     ``all:tcsxtce-0`` refuse them too, as nothing defines that.
