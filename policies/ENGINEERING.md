# Engineering policy

## Design hierarchy
1. Correctness and preservation of machine state.
2. Security and isolation.
3. Recoverability and observability.
4. Portability and interoperability.
5. Performance and resource efficiency.
6. Convenience and presentation.

A lower priority must not undermine a higher one without an explicit decision record.

## Architecture discipline
- Preserve distinctions between logical machine, host, runtime instance, persistent state and seat.
- Keep host-specific mechanisms behind explicit interfaces.
- Make state ownership and authority unambiguous.
- Define failure behaviour, rollback and recovery alongside success paths.
- Version persistent formats and externally consumed protocols.
- Avoid hidden global state and implicit network dependencies.
- Do not build speculative abstractions without a demonstrated use case.

## Dependencies and performance
Prefer maintained, permissively licensed dependencies with active security practices. Pin versions reproducibly. Measure before optimising. Benchmarks must state hardware, revision, workload, warm-up, repetitions and variance.

## Workstream delivery

All workstream changes are developed on dedicated workstream branches and promoted to `main` only as noteworthy, coherent updates after the applicable code-quality checks and test tiers pass. See [branching policy](BRANCHING.md) and [testing policy](TESTING.md).
