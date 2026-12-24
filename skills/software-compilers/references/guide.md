# An expression returns the right boolean and still executes the wrong call

A small language gives `&&` higher precedence than `||` and evaluates both operators with short-circuit semantics. The implementation compiles `true || false && mark()` to a result of true, but the function increments a counter unexpectedly.

## Record independent expectations

The expected tree is `OR(true, AND(false, mark()))`. The expected result is true and the counter stays zero. Also test `true || false && false`. This distinguishes the correct grouping from a left-to-right parse that can still skip the call in the first example.

| First disagreement | Inspect next |
| --- | --- |
| Operators split into separate tokens | Lexer matching rules |
| Wrong tree shape | Binding power and associativity |
| Correct tree with unconditional call | Control-flow lowering |
| Only optimized output calls the function | Side-effect declarations and the first transforming pass |

For logical OR, branch directly to the result when the left operand is true. Evaluate the right operand only on the other edge. Merge the constant and computed values using the representation's control-flow conventions. Eager selection can return the correct value after already executing both operands.

Require one call for `false || true && mark()`. Reject `true || && false` at the unexpected operator, verify recovery on the next statement and withhold executable output for the invalid expression.

[LLVM parsing and syntax trees](https://llvm.org/docs/tutorial/MyFirstLanguageFrontend/LangImpl02.html) · [LLVM IR generation](https://llvm.org/docs/tutorial/MyFirstLanguageFrontend/LangImpl03.html) · [LLVM control flow](https://llvm.org/docs/tutorial/MyFirstLanguageFrontend/LangImpl05.html)

## Boundary case

Lower true OR mark() into a branch with the call confined to the false edge. A simplifier may replace the entire expression with true. It must also preserve an empty effect trace. If a pass first moves mark() into the predecessor, the following constant fold may merely expose an earlier mistake. Replay pass prefixes under identical options, recording the first prefix with a changed effect trace. Check every intervening prefix when a later pass can undo the symptom. Flip the left operand to false and require exactly one call, even when mark returns false.
