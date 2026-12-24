# Converging three implementations of a destructive action

Settings, project details and a confirmation dialog each render a different delete button. Two share the same visual emphasis while the third is deliberately quiet until confirmation.

## Separate appearance from action

Give the shared control a destructive intent and an independent emphasis choice. Define roles for foreground, surface, border and focus indication. Resolve each across light, dark and high-contrast themes. Keep the deletion workflow in the host because deleting a local draft and closing an account have different confirmation and recovery rules.

A universal component with dozens of booleans can encode impossible states. List valid combinations first. If an icon-only control cannot meet the same labeling contract, require a supplied accessible name or use a separate public variant.

## Prove a safe migration

Capture keyboard use, pointer use and double activation while a request is pending. Require one request, visible pending feedback and a recoverable failure. Verify label wrapping with a long translation. Compare focus placement after success and cancellation.

Track the number of remaining direct visual overrides at these call sites. Removing duplicate values is useful only if the original tasks remain operable.

## Choose the abstraction boundary

| Difference found | Appropriate change |
| --- | --- |
| Every destructive foreground fails contrast in dark mode | Resolve the shared semantic color |
| Only compact controls clip labels | Revisit the control's sizing rule |
| Account closure requires a second confirmation | Keep the workflow in its host |
| One container supplies an invalid height | Fix that layout before adding a variant |

[Design Tokens Community Group format](https://www.designtokens.org/tr/2025.10/format/)
