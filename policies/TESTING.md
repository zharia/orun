# Testing policy

| Layer | Purpose | Expected use |
|---|---|---|
| Unit | Pure logic and local invariants | Frequent; fast |
| Component | A subsystem through real interfaces | Relevant changes |
| Integration | Multiple real subsystems | CI and milestone gates |
| End-to-end | User-visible machine lifecycle | Milestone and release gates |
| Regression | Previously observed defects and invariants | Permanent after defect fixes |
| Security | Threat-specific abuse and boundary tests | Security-sensitive changes |
| Performance | Reproducible resource and latency measurements | Baselines and material changes |

Tests should assert meaningful behaviour, not implementation trivia. Avoid flaky timing assumptions. Declare prerequisites for QEMU, hardware acceleration, network peers and privileged access. A passing test proves only what it exercised; track missing coverage as debt.
