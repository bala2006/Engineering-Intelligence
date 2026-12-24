# A copied header reads a field from its original object

A header stores the raw line in a `std::string` and keeps a `std::string_view` into its own value field. A default copy creates independent text storage but copies the view's position in the old storage. The copied header can appear correct while both objects contain identical text.

## Make the discrepancy observable

Copy a header containing the value `alpha`. Change the source value to `omega` with an in-place character edit that preserves storage. The copy must still report `alpha`. Repeat with short and long lines and exercise moves separately. A successful move for one length cannot establish that internal views remain valid for every representation.

## Compare repair options

Store an offset and length and create the view from the current owning string on demand. Validate the offset against the current size before subtracting it to check the length. Keep the raw line immutable or recompute offsets on edits. Define the moved-from object's permitted operations so stale offsets cannot be used.

Owning the extracted field separately simplifies independent mutation at the cost of duplication. Custom copy and move operations can rebind views but create extra paths for invariant drift.

After the repair, exercise vector growth, source destruction and both kinds of assignment. Verify field text and documented invalidation behavior without dereferencing expired views in tests.

[C++ draft on string views](https://eel.is/c++draft/string.view) · [C++ object lifetime](https://eel.is/c++draft/basic.life)

## Boundary case

A session acquires a file, then registers a callback that can throw. Closing the file only in the session destructor leaks it on failed construction. Declare a file owner before a registration owner so registration tears down first. If registration itself can publish before throwing, its implementation needs a rollback guard or an atomic contract. Inject faults before acquisition, after file acquisition and after registration. Expect zero live callbacks and the original handle count each time. Repeat while replacing a live session. If replacement promised an unchanged old session on failure, check the old callback still works.
