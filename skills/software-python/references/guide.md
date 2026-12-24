# Stream a large CSV safely

A command validates a file, counts rejected rows and writes accepted rows. A quick implementation scans the iterator for a header and statistics, then loops again to write. It succeeds for a list fixture but writes nothing for a generator.

Read the header once, validate column identity and update counts during the output pass. Keep source and destination open for the lifetime of iteration. Use the CSV parser's newline handling and declare the input encoding. Reject ambiguous duplicate column names. Treat empty input and a valid header with zero data rows as separate cases.

For all-or-nothing output, stage a temporary file in the destination directory and close it before replacement. Check permission to replace existing output. Publishing incremental chunks improves time to first result but requires a contract for incomplete files. A rename alone does not establish crash durability on every filesystem.

Inject a malformed record near the end and an error on write. Check the prior destination, temporary-file cleanup, exit status, stderr and exact Unicode content. Track peak memory across tenfold growth while holding maximum record size constant.
