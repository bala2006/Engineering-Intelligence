# A guard changes cover every decision tick

Two cover points score 0.72 and 0.73. Small fluctuations in estimated distance reverse their order repeatedly. Each switch cancels a path and requests another. The guard spends most of the encounter turning in place.

## Distinguish goal churn from path failure

Freeze the goal while preserving the same obstacles. If the guard reaches cover, inspect the score history. If it stalls with a fixed goal, inspect navigation reachability and local crowd avoidance first.

For the unstable choice, try a switching margin larger than measured noise and a short commitment interval. Keep an immediate exception for invalid or dangerous cover. A fixed cooldown alone reduces churn but can leave a guard committed to unusable cover. Use stable tie-breaking for equivalent choices and verify each abandoned point releases its reservation.

## Compare the encounter

Replay both an empty corridor and a crowd with identical initial seeds. Record time to first cover, switches per agent, path requests per tick and worst decision duration. Close the chosen doorway halfway through. Require prompt reassessment, eventual reachable cover or a deliberate fallback, and no stranded reservations.

[Unreal Engine behavior trees](https://dev.epicgames.com/documentation/en-us/unreal-engine/behavior-tree-in-unreal-engine---overview) · [Godot navigation agents](https://docs.godotengine.org/en/stable/tutorials/navigation/navigation_using_navigationagents.html)
