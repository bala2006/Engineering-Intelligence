# A healing action is interrupted on the commit tick

A player begins drinking a potion. Damage can interrupt the action during windup. Healing and item consumption should happen together. A collision and the scheduled completion can arrive on the same tick.

## Choose a tie rule

Write an explicit example rule for this game. Resolve incoming interrupts before completing windups. Reserve the item at start, release it on interruption and consume it only on successful healing. If a different design rewards last-moment completion, reverse the priority consistently in both simulation and feedback.

| Incoming event | Expected result under this rule |
| --- | --- |
| Damage one tick early | Windup ends and reservation releases |
| Damage on completion tick | No heal and no item consumed |
| Damage one tick late | One heal and one item consumed before damage |
| Repeated completion event | Previously committed action remains unchanged |

## Test the feedback path

Deliver a delayed animation marker from the cancelled action after a new action starts. Check the action identity before accepting the marker. Reload a save during windup and verify the chosen reservation policy. Across all paths, compare item totals, health deltas and number of visible success effects with the event log.

[Unreal Engine gameplay framework](https://dev.epicgames.com/documentation/en-us/unreal-engine/gameplay-framework-in-unreal-engine)
