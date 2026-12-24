# One library, two resolved versions

A vendor lists a fixed version of a serialization package. The top-level application already references that release, but a worker image contains an older transitive copy. Use the package manager's resolved dependency report and the image inventory to identify which parent supplies each copy. Keep the advisory identity and fixed version beside the inventory snapshot.

Prefer updating the parent to a supported release. A temporary resolution override can shorten response time if compatibility is documented and tested. Record the override owner and removal condition. If a distribution backported the fix without changing the upstream version, require the distribution's matching package revision and notice.

Exercise stored fixtures, current wire compatibility and rollback readers with both workers and application. Rebuild from the locked inputs. Compare actual packaged versions for each architecture and release channel. Retain the new artifact identifiers and deployment records.

If the dashboard still reports an older release, compare the inventory timestamp with rollout status and check queued worker images. Keep affected environments open until evidence covers them. Report uncertainty explicitly when a third-party component lacks a reliable inventory.
