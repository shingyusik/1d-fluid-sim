# Oracle 1D

Rust-only 1D hydraulic network solver for building HVAC chilled/hot water flow balancing.

## Scope authority

MVP status: **complete** against `docs/mvp_definition.md`.

MVP scope is fixed in:

```text
docs/mvp_definition.md
```

If a feature is not in that document's acceptance criteria, treat it as Post-MVP unless the MVP definition is explicitly updated.

## MVP scope

- Target: small building HVAC chilled/hot water flow-balancing cases
- Language: Rust only
- Interface: CLI
- I/O: JSON input and JSON output
- Analysis: steady-state incompressible hydraulics
- Solver: graph network, mixed pressure + component-flow formulation
- Components: pressure boundary, pipe, pump, valve
- Balancing: target-flow error, RMS imbalance, max absolute imbalance
- Scenario: single-valve opening sweep with summary and diagnosis

Explicitly excluded from MVP:

- Python, C++, GUI, thermal model, transient model, BMS integration
- automatic pipe/pump sizing
- multi-valve optimization
- CSV/report export
- sparse solver/analytic Jacobian/performance optimization

## Quickstart

```bash
cargo test
cargo run -p oracle-1d -- examples/hvac_simple_loop.json
cargo run -p oracle-1d -- examples/hvac_two_branch.json
```

Valve sweep summary:

```bash
cargo run -p oracle-1d -- sweep-valve examples/hvac_two_branch.json valve_b 0.3 1.0 0.1 --summary
```

Valve sweep diagnosis:

```bash
cargo run -p oracle-1d -- sweep-valve examples/hvac_two_branch.json valve_b 0.3 1.0 0.1 --diagnose
```

## Documentation

- `docs/mvp_definition.md` — MVP boundary and acceptance criteria
- `docs/architecture.md` — system architecture
- `docs/case_format.md` — JSON input format
- `docs/physics_and_units.md` — binding units/sign conventions
- `docs/component_model.md` — pipe/pump/valve equations
- `docs/solver_design.md` — solver formulation
- `docs/flow_balancing.md` — target-flow imbalance scoring
- `docs/valve_opening_sweep.md` — valve sweep scenario runner
