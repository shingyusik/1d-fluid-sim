# Component Model

## Goal

This document defines the MVP hydraulic component conventions for the 1D fluid simulator.

The initial target is building HVAC chilled/hot water flow balancing.

For the binding project-wide unit, sign, pressure-delta, and residual conventions, see `docs/physics_and_units.md`. This document describes component-specific models under those conventions.

## Global Conventions

### Units

The MVP uses SI units only.

- pressure: Pa
- flow rate: m³/s
- length: m
- diameter: m
- roughness: m
- density: kg/m³
- dynamic viscosity: Pa·s

### Direction

Every component is directed.

```text
from -> to
```

Positive flow means flow from `from` to `to`.
Negative flow means reverse flow.

### Pressure Delta

For every component:

```text
pressure_delta_pa = P_from - P_to
```

This is also what the JSON output reports.

For passive loss components such as pipes and valves, positive flow usually implies positive `pressure_delta_pa`.
For pumps, positive flow usually implies negative `pressure_delta_pa` because the pump raises pressure from inlet to outlet.

### Component Residual Sign

The solver uses the following residual convention:

```text
R = 0 at a valid solution
```

Passive loss:

```text
R = (P_from - P_to) - loss(Q)
```

Pump gain:

```text
R = (P_from - P_to) + gain(Q)
```

## Pipe

### JSON

```json
{
  "id": "pipe_1",
  "type": "pipe",
  "from": "a",
  "to": "b",
  "length_m": 50.0,
  "diameter_m": 0.05,
  "roughness_m": 0.000045,
  "minor_loss_k": 1.0
}
```

### Model

The MVP pipe model uses Darcy-Weisbach pressure loss:

```text
ΔP = sign(Q) * (f * L/D + K) * ρ v² / 2
```

Where:

```text
Q = flow rate, m³/s
A = πD²/4
v = Q/A
ρ = density
f = Darcy friction factor
L = pipe length
D = pipe diameter
K = minor loss coefficient
```

### Fluid Properties

Current hard-coded water properties:

```text
ρ  = 997.0 kg/m³
μ  = 0.00089 Pa·s
```

These approximate water near room temperature. They should later move into case-level fluid settings.

### Reynolds Number

```text
Re = ρ |v| D / μ
```

### Friction Factor

MVP friction factor:

```text
if Re < 1:
    f = 0
else if Re < 2300:
    f = 64 / Re
else:
    f = Swamee-Jain/Haaland-like explicit approximation
```

Current turbulent approximation in code:

```text
f = 0.25 / [log10(roughness/D/3.7 + 5.74/Re^0.9)]²
```

### Notes

- The pressure loss preserves flow sign.
- Reverse flow yields negative loss.
- `minor_loss_k` defaults to `0.0` if omitted.

### Known Limitations

- No explicit laminar-turbulent smoothing.
- No temperature-dependent viscosity.
- No local fitting library yet.
- No pipe material catalog yet.

## Pump

### JSON

```json
{
  "id": "pump_1",
  "type": "pump",
  "from": "inlet",
  "to": "outlet",
  "curve": {
    "type": "quadratic",
    "shutoff_head_pa": 200000.0,
    "max_flow_m3_s": 0.05
  }
}
```

### Model

The MVP pump uses a quadratic pressure gain curve:

```text
gain(Q) = shutoff_head_pa * (1 - (|Q| / max_flow_m3_s)²)
```

The pump residual is:

```text
R = (P_from - P_to) + gain(Q)
```

Because a pump normally raises pressure from `from` to `to`:

```text
P_to > P_from
P_from - P_to < 0
```

### Notes

- `from` should be pump inlet.
- `to` should be pump outlet.
- The current curve uses `abs(Q)` for curve evaluation.
- The model does not yet enforce a no-reverse-flow constraint.

### Known Limitations

- No speed ratio / affinity law yet.
- No efficiency curve.
- No power calculation.
- No operating envelope diagnostics.
- No NPSH/cavitation check.
- No shutoff/deadhead warning.

## Valve

### JSON

```json
{
  "id": "valve_1",
  "type": "valve",
  "from": "a",
  "to": "b",
  "kv": 10.0,
  "opening": 0.7
}
```

### Model

The MVP valve uses a simplified Kv relation.

```text
Q_m3_h = effective_Kv * sqrt(ΔP_bar)
```

Rearranged pressure drop:

```text
ΔP_bar = (Q_m3_h / effective_Kv)²
ΔP_pa  = ΔP_bar * 100000
```

Where:

```text
effective_Kv = kv * max(opening, 0.01)
Q_m3_h = Q_m3_s * 3600
```

The solver preserves flow sign:

```text
loss(Q) = sign(Q) * ΔP_pa
```

Valve residual:

```text
R = (P_from - P_to) - loss(Q)
```

### Opening Convention

`opening` is a normalized value:

```text
0.0 = closed
1.0 = fully open
```

MVP lower bound:

```text
opening >= 0.01
```

This avoids infinite pressure drop and singular numerical behavior.

### Known Limitations

- Linear opening-to-Kv relationship is oversimplified.
- No equal-percentage valve curve.
- No authority calculation.
- No actuator/control model.
- No hard closed valve model.

## Pressure Boundary Node

### JSON

```json
{
  "id": "return_header",
  "boundary": {
    "type": "pressure",
    "pressure_pa": 0.0
  }
}
```

### Model

A pressure boundary fixes node pressure.

Pressure boundary nodes:

- are excluded from unknown pressure variables
- do not receive mass conservation equations in MVP
- can act as source or sink

### Notes

Use at least one pressure boundary per connected hydraulic network.

Common HVAC examples:

- pump inlet reference pressure
- return header reference pressure
- tank/open reservoir reference pressure

### Known Limitations

- No flow boundary yet.
- No fixed demand/load component yet.
- No connected-component validation yet.

## Plugin-Like Component Direction

MVP uses built-in enum components:

```text
Pipe
Pump
Valve
```

This keeps JSON parsing and validation simple.

The intended extension path is plugin-like, but not dynamic plugins yet:

```text
v1: built-in enum components
v2: component equation modules with analytic derivatives
v3: optional custom component registry
v4: dynamic plugins only if truly needed
```

Near-term component additions:

1. fixed flow demand
2. check valve
3. balancing valve with target flow metadata
4. heat exchanger hydraulic resistance
5. pump speed ratio and power estimate

## Validation Rules

Current implemented validation:

- node IDs must be unique
- component IDs must be unique
- component endpoint node IDs must exist
- at least one pressure boundary is required

Recommended next validation:

- connected-component detection
- pressure boundary per connected component
- positive pipe length/diameter
- positive pump curve values
- valve `0 <= opening <= 1`
- positive Kv
- warnings for isolated nodes

## Result Interpretation

Each component result reports:

```json
{
  "flow_m3_s": 0.003,
  "pressure_delta_pa": 120000.0
}
```

Interpretation:

- positive `flow_m3_s`: flow from `from` to `to`
- negative `flow_m3_s`: reverse flow
- positive `pressure_delta_pa`: pressure drop from `from` to `to`
- negative `pressure_delta_pa`: pressure rise from `from` to `to`

For a pump, negative pressure delta with positive flow is normal.
