# A profile update that clears stored values

An older profile client omits fields the user left untouched. A new code generator sends explicit null for each absent value. The service treats omission as preservation and null as a request to clear the field. Both payloads pass a permissive schema check.

Create a disposable profile with a known display name and biography. Through each supported client, modify the display name only. Capture the serialized update using synthetic values and pass it to both the old and proposed service versions. Read the stored result independently. Require that the biography remains unchanged. Also send an explicit clear operation and verify the documented result.

If only the new client fails, inspect serializer defaults and how the client represents three states. If both clients fail against the new provider, trace normalization before the persistence layer. A generated mock using the same serializer as the client can reproduce the mistake on both sides and miss the disagreement.

Evaluate a dedicated patch representation against a serializer override. A global override can change unrelated endpoints that depend on explicit null. Prefer the smallest boundary with the right semantics. Add a recorded fixture for each behavior and validate success status, returned representation and persisted row. Include one invalid field to verify that partial updates obey the documented atomicity rule.
