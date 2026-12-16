# Start here

Constraint programming separates what makes an answer legal from how to find one. Propagation removes values that have lost support; search splits the remaining choices. The problem specification stays the same when you change the scheduling policy or search heuristic.

![Three steps in a propagation loop](../diagrams/fixed-point.svg)

## Suggested reading paths

- [Model a puzzle](02.md), then [follow the solving loop](03.md).
- [Choose a worklist policy](04.md) and [check what supports each domain value](05.md).
- [Compare constraint domains](06.md) before choosing [branching and optimization policies](08.md).

## Fair worklist lab

Run the same finite-domain propagation problem under FIFO and LIFO worklists. Compare both closures with an independent enumeration of allowed assignments in this small, acyclic fixture.

- [Python source](../examples/python/reified_worklist.py)
- [Rust source](../examples/rust/reified_worklist.rs)

## Reified relation lab

The model records whether one paper label is smaller than another using a Boolean variable. Forcing that indicator to true feeds a restriction back into both label domains. Merely posting an implication would miss some of what the full equivalence says.

[Run the lab](../labs/README.md) · [Check your understanding](review.md)
