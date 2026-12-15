# Runnable labs

## Taxonomy

[Python](taxonomy.py) · [Rust](taxonomy.rs)

Subclass edges point from subtype to supertype. Transitive reflexive closure answers named-subclass queries in this restricted fragment. Two distinct names in a directed cycle have the same extension, not necessarily the same spelling. Realization propagates asserted types upward. A missing type is not a negative assertion; this lab does not handle role restrictions, disjointness, or complex concept definitions. Tests use reachability from each of eight assertion sets on all 512 three-node graphs.

## Diagnosis

[Python](diagnosis.py) · [Rust](diagnosis.rs)

Two buffers with high inputs feed an AND gate. Healthy behaviors are implications of the corresponding health assumptions. A relaxed assumption removes its constraint; it does not prescribe how the component failed. Given a low gate output, either buffer or the gate could explain the observation. Keep inclusion-minimal diagnoses, not just diagnoses with the fewest components. The reference independently enumerates signal assignments, records exactly which healthy behaviors each assignment violates, and checks the 64 mask/value cases (including malformed combinations with no consistent signal assignment).

From the repository root:

```sh
for lab in taxonomy diagnosis; do
  python3 labs/$lab.py --test
  rustc --edition=2021 -D warnings --test labs/$lab.rs -o /tmp/$lab-test
  /tmp/$lab-test
  rustc --edition=2021 -D warnings labs/$lab.rs -o /tmp/$lab
  python3 labs/$lab.py
  /tmp/$lab
done
```
