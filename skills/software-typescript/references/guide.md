# Make loading states unambiguous

A widget exposes loading, data and error independently. A late request can set an error beside newer data and the UI cannot tell whether that data is usable. List the intended render states before changing types.

Use explicit idle, pending, ready, refreshing and failed variants. Refreshing carries previous data and a request identity. Decide whether failed refreshes retain previous data. Make that choice visible in the type, and require the reducer to match the current request identity before accepting a terminal event.

Validate the response from unknown at the network boundary. Check that the array exists and every element has the required fields. If forward compatibility requires skipping an unsupported element, return a visible partial-result warning. A blanket assertion hides incompatible producers until rendering.

Exercise the reducer with two requests finishing in reverse order, a response containing null in the middle, and a future discriminator. Add a compile-time exhaustiveness check so adding a variant identifies incomplete renderers. Verify actual browser output too, since compiler success says nothing about older stored payloads.
