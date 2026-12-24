# A page boundary that loses items

A pull request replaces offset pagination with a timestamp cursor to reduce database work. The example contains monotonically increasing timestamps. Its tests demonstrate fewer reads and an unchanged first page. Check the contract for ordering, duplicate times, concurrent inserts and cursor stability across deployments.

Construct a fixed dataset with three records sharing a timestamp and a page size of two. Ask for the next page using the emitted cursor. If the query sorts only by timestamp and filters strictly below the last value, the third record disappears. An inclusive predicate can repeat an entire page. Before filing a defect, inspect constraints on the actual stored timestamp precision and whether a uniqueness guarantee excludes ties.

If ties are valid, attach the three-row example, reference the changed cursor predicate and describe the lost item. Recommend testing a total ordering such as timestamp plus a unique immutable key. The continuation predicate must use the same ordering and direction. Check index support and determine how outstanding old cursors are handled.

Run the example against the parent revision. If it already fails there, identify which behavior this change preserves or worsens. If the proposed bug depended on mutating the dataset, state the consistency contract required to call it a defect.

A complete review records exactly which revisions, cases and configurations were examined. A green test suite alone does not answer the ordering question.
