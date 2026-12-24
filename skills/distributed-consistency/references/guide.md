# Read a profile immediately after saving

A profile editor confirms a save then shows old content from a nearby replica. The requirement is read-your-writes for the editor within a session. Public profile viewers can tolerate a short delay. Requiring every public read to cross regions adds latency without serving that requirement.

Return the committed revision with the save. Carry the minimum acceptable revision on subsequent session reads for that profile. Serve from a replica only if it has applied at least that revision. Otherwise wait within the deadline, route to the authority or show the acknowledged edit as pending verification.

Check revision semantics after failover. A counter reused by a new leader can make an unrelated write appear newer. Require a comparable store-issued position or use an authoritative read. If failover can discard acknowledged writes, routing alone cannot repair the durability contract.

Delay one replica, save twice and interleave reads across regions. Verify the editor never regresses after observing the newer revision. Record added latency, fallback rate and catch-up time. Reconcile explicitly if a later conflicting edit supersedes the user's version.
