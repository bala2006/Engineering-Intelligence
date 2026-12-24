# A successful export that hangs

A supervisor asks a converter for JSON. It reads stdout to EOF and only then reads stderr. A large conversion fills the diagnostic pipe, blocking the converter before it closes stdout. Raising the timeout postpones the symptom.

Replace the converter in a test with a local helper that writes several MiB to stderr before a small valid stdout record. Start draining both pipes before waiting for exit. Retain a bounded diagnostic tail with a truncation flag. If stdout exceeds the record limit, fail explicitly and keep draining or terminate the job. Silently parsing a prefix can publish incomplete data.

Next let a child return success while a descendant keeps a pipe open. A process exit timeout alone misses this case. Include stream completion in the deadline and use host-supported process supervision when the caller owns the entire tree. Never terminate unrelated processes by name.

Require one complete schema-valid record and success status before publication. Repeat with valid JSON followed by a failing exit and with a closed reader. Neither may replace the last good export.
