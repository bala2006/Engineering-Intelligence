# Last available seat

Two requests read one available seat, create distinct reservations and each sets available to zero. The final count looks plausible while reservations exceed capacity. Checking only the counter misses the error.

Within one transaction decrement the flight's remaining capacity only if it is positive. Require exactly one affected row before inserting the reservation. Constrain reservation identity to handle retries. If insertion fails, roll back the decrement too. A second request for the same identity should reconcile against the recorded reservation before declaring sold out.

For numbered seats a unique key on flight and seat can own the exclusion directly. For a cross-flight quota an individual flight row may be insufficient. Consider a quota owner row or serializable validation and retry the entire decision on conflict. Keep external notification outside retried work.

Start two clients on a barrier. Include two distinct reservations, duplicate identity, cancellation before commit and response loss after commit. Read capacity and reservations from a fresh connection. Their sum must equal initial capacity after accounting for cancellations. Measure conflicting retries and lock waits under hotspot load.
