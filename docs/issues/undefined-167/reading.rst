167. .. _reading-undefined-167:

     **An XTCE 1.2 service reference that names two services**
     (`undefined 167`_). By default tcs-xtce refuses as unsupported an
     XTCE 1.2 ``ServiceRef`` whose text names another service than its
     ``serviceRef`` attribute (``--resolve-open v12-service-ref:reject``;
     see `Reading XTCE 1.2`_). One whose text names the attribute's
     service is read. ``v12-service-ref:attribute-wins`` takes the
     attribute's service and drops the text, which the conversion reports
     as left out.
