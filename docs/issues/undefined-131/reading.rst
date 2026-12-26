131. .. _reading-undefined-131:

     **A** ``MathOperation`` **that leaves more than one value**
     (`undefined 131`_). By default tcs-xtce refuses as unsupported a
     ``MathOperation``, of a ``MathOperationCalibrator`` or of a
     ``MathAlgorithm``, that leaves more than one value on its stack,
     saying how many (``--resolve-open stack-result:reject``). Under
     ``stack-result:top`` the value on top of the stack, the last
     pushed, is the result, and the others are ignored, as an RPN
     calculator shows only the top of its stack. One that leaves no
     value, or whose operator finds too few operands, gives no result
     under any reading, and is refused as an issue in the document (see
     `Issues in the documents`_), as tcs-xtce 0 refused it and, before
     this issue, one that left more than one too.
