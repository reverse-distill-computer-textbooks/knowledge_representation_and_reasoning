# Cross-chapter review

## Materialization and withheld conclusions

**Question.** A device is known to be a photocell. The knowledge base says every photocell is a sensor. It has no fact about waterproofing. What can an open-world classifier return?

**Answer.** It can return sensor as an inferred type. Neither waterproof nor not waterproof follows solely from absence. Record which kinds of evidence the classification engine actually uses.

## Two consistent candidates

**Question.** A predicted signal is absent. Relaxing either of two assumptions restores consistency, but the monitor has no other measurements. Is one necessarily a better explanation?

**Answer.** Not by consistency or subset minimality alone. Add a principled likelihood or cost model, or choose a new measurement that separates the candidates. Report the tie rather than hiding it by enumeration order.

## Picking a representation budget

**Question.** Most catalog queries only check subclass typing, but a few must enforce mutual exclusion and existential conditions. What should you measure before adding a richer language everywhere?

**Answer.** Compare which queries require the extra semantics, the cost of classifying and updating data, and how the engine explains unknown results. Keep the simple fragment for data that does not need the additional rules, provided the boundary has a precise meaning.
