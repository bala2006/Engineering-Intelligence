# Two towers target the same nearly defeated unit

Both towers read the enemy list and attempt to reduce health during one tick. Each tower also grants a reward if its hit defeats a unit. Solving a local borrow error by locking the whole world serializes updates without defining who earns the reward.

## Choose the game rule first

If shots are simultaneous, gather hit intents from a shared read-only snapshot. Include tick, target generation, source identity and damage. Group by target and sort by a stable gameplay identifier when attribution depends on order. Apply damage through one owner. Emit a defeat event only for the transition from alive to defeated.

If a tower should retarget after a previous shot, a serial turn order better expresses the rule. The snapshot version would waste shots unless an explicit retarget pass exists.

## Challenge the implementation

Use a target with three health and two shots of two damage. Reverse spawn order and vary worker count. Require the same final health policy, a single defeat and the same credited source. Remove the target before applying delayed hits, reuse its slot and verify the new entity takes zero inherited damage.

[Rust borrowing rules](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)
