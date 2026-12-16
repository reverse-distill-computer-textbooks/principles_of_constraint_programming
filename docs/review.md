# Cross-chapter questions

## Does reaching a fixed point solve the problem?

Not by itself. It says none of the selected propagators currently removes another value. A stronger propagator or a search decision may still detect incompatibility. An empty domain is stronger evidence: no full assignment can use a value from it.

## When can you change the order of propagators?

For finite domains with sound monotone, contracting propagators, a schedule that eventually runs every newly relevant propagator reaches the common closure from the same input. Runtime may change. Dropping a needed wake-up can stop prematurely.

## How do exact support and interval bounds differ?

An exact support test tracks possible values or tuples. Bounds can compactly represent the extremes while leaving holes unmentioned. For example, a relation between integers that permits only 1 and 3 is not equivalent to the interval 1 through 3.

## What does reification buy?

A Boolean variable for the truth of a constraint lets the model reason in both directions. If the indicator is false, the relation must not hold. A one-way implication from the indicator to the constraint does not enforce that case.

## When does an optimization search finish?

When it has a feasible incumbent and can rule out every solution that would improve it. A bound without a witness is not a feasible objective, and a feasible witness without a bound does not certify optimality.
