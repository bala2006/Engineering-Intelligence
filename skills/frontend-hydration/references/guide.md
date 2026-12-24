# A localized timestamp replaces the wrong row

An activity feed is sorted by recency. The server formats a relative timestamp using its clock. On the browser, a fresh data request inserts a row and the locale changes the displayed time before hydration finishes.

## Divide the evidence

Inspect the raw response and the DOM with application scripts paused. If the order already differs, inspect invalid nesting or an intermediary's HTML transformation. If they agree, replay the initial browser render using exactly the server's serialized feed revision and reference instant. Change locale and refresh timing independently to isolate each mismatch.

| Input | Stable first render | Enhancement after ownership transfers |
| --- | --- | --- |
| Feed | Same ordered public records | Revalidate using stable record IDs |
| Time | Shared formatted text or fixed representation | Recompute relative time in the viewer's zone |
| Interaction | Stable labels and targets | Bind current record actions |

A client-only feed avoids comparison but removes immediately readable content. Prefer shared initial data when server delivery matters. Serialize only values intended for the viewer with the framework's supported encoding.

Test a slow script load across a minute boundary. Confirm a clicked row still opens its original record and hydration produces no unexpected replacement.

[React hydration contract](https://react.dev/reference/react-dom/client/hydrateRoot)
