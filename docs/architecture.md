# Architecture

## Decision summary

Oracle 1D uses a Rust-only backend. The MVP focuses on HVAC chilled/hot water flow balancing.

```text
JSON case
  -> model
  -> graph validation
  -> equation assembly / residual
  -> solver backend
  -> JSON result
```

## Workspace

```text
crates/engine  # reusable library
crates/cli     # command-line runner
examples/      # runnable JSON cases
docs/          # design notes
tests/fixtures # future integration fixtures
```

## Solver formulation

MVP architecture is mixed pressure + flow:

- unknowns: node pressure and component flow
- equations:
  - component pressure-flow relation
  - node mass conservation for non-boundary nodes
  - pressure boundary constraints

Current code includes an MVP placeholder iterative backend. The next major implementation step is a robust Newton solver with numerical Jacobian.
