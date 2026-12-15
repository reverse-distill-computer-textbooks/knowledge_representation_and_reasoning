# Start here

A catalog can record an observation, infer what kind of object it describes, and suggest a possible explanation when a prediction fails. These tasks ask different things of the same facts. This guide makes you choose an inference contract before choosing an implementation.

## Edition and route

Match section IDs to the [printed table of contents](https://external.dandelon.com/download/attachments/dandelon/ids/DE0047C2952190297B38CC12579F90033FE50.pdf) or use the [chapter index](../CHAPTERS.md). Read [Chapter 2](02.md) alongside [Chapter 3](03.md) for meaning versus modelling. Then compare [Chapter 9](09.md) for descriptions, [Chapter 13](13.md) for explanations, and [Chapter 16](16.md) for the cost of expressive features.

![A knowledge base supports different queries](../diagrams/inference.svg)

## Taxonomy lab

Explore finite subclass reachability and inherited types: [Python](../labs/taxonomy.py) · [Rust](../labs/taxonomy.rs). Mutual reachability means two class names have the same extension in every model of those inclusions. It does not force the names to be spelled the same or equate any individuals. Missing edges or types do not supply negative facts.

## Diagnosis lab

Find subset-minimal ways to relax healthy-component assumptions in a small synthetic circuit: [Python](../labs/diagnosis.py) · [Rust](../labs/diagnosis.rs). A consistent diagnosis makes the evidence possible. It need not force the evidence, be unique, name the actual fault, or minimize the number of components.

See the [lab instructions](../labs/README.md) and the [cross-chapter review](review.md).
