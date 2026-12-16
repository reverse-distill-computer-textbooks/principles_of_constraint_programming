# Worklists and a reified relation

Run from the repository root:

```sh
python3 examples/python/reified_worklist.py
python3 examples/python/reified_worklist.py --test
rustc --edition=2021 -D warnings examples/rust/reified_worklist.rs -o /tmp/reified-worklist
/tmp/reified-worklist
/tmp/reified-worklist --test
rustc --edition=2021 -D warnings --test examples/rust/reified_worklist.rs -o /tmp/reified-tests
/tmp/reified-tests
```

Three label variables X, Y and Z range over 0–2. The indicator B is true exactly when X < Y; a separate constraint requires Y ≠ Z. Each propagator removes values without a supporting tuple. A fair rescheduling policy runs affected propagators again after a domain change. The printed masks set bit `i` when value `i` is present, so masks 3, 6, 2, 1 correspond to X={0,1}, Y={1,2}, B={true}, Z={0}.

The two schedules are checked against a direct projection of the full satisfying assignments for all 2,048 initial domain combinations. The agreement with global projection is specific to this fixture's structure, not a claim that local propagation is globally complete for arbitrary networks.
