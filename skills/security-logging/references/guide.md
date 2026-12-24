# Measure a synchronization failure

A support team needs counts of sync outcomes by client generation and latency band. The existing record includes document names, arbitrary messages and request context. Start with the intended dashboard. It needs no document name, exact time of creation or message body.

Define a closed set of stages and outcomes. Map internal errors to these categories where their meaning is known. Use a distinct unknown category rather than treating missing evidence as success. Bucket measured latency only after validating its unit and range. Record dropped-event counts separately to make coverage visible.

Compare field selection at creation with a final redaction filter. Selection reduces downstream exposure when new input fields appear. A sink filter offers defense in depth but cannot recognize every future field. Disable automatic context capture where it would reintroduce discarded input.

Insert synthetic markers in nested inputs and fake error descriptions. Capture serialized output from normal, retry and formatter-failure paths. Compare the entire resulting schema against a literal expectation, verify the original input remains unchanged, and check the configured retention and readers. If an exporter adds unexpected tags, correct its mapping and repeat.
