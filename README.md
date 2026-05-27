# Oracle 1D

Rust-only 1D hydraulic network solver for building HVAC chilled/hot water flow balancing.

## MVP scope

- Target: building HVAC flow balancing
- Language: Rust only
- Solver structure: graph network, mixed pressure + flow formulation
- Analysis: steady-state incompressible hydraulics first
- I/O: JSON input and JSON output
- Components: built-in pipe, pump, and valve now; plugin-like component boundary later
- Flow balancing: optional target flows produce per-component errors and RMS/max imbalance scores
- Physics/unit convention: SI-only, signed flow by component direction, `pressure_delta_pa = P_from - P_to`
- Excluded from MVP: Python, C++, GUI, thermal model, transient model, BMS integration

## Run

```bash
cargo run -p oracle-1d -- examples/hvac_simple_loop.json
```
