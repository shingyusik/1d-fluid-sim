# JSON Case Format

Top-level fields:

- `version`: schema version string
- `units`: currently `si`
- `nodes`: array of nodes
- `components`: array of hydraulic components
- `targets`: optional array of target component flows for balancing output

## Node

```json
{ "id": "return_header", "boundary": { "type": "pressure", "pressure_pa": 0.0 } }
```

Nodes without `boundary` are internal unknown-pressure nodes.

## Components

### Pipe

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

### Pump

```json
{
  "id": "pump_1",
  "type": "pump",
  "from": "a",
  "to": "b",
  "curve": {
    "type": "quadratic",
    "shutoff_head_pa": 200000.0,
    "max_flow_m3_s": 0.05
  }
}
```

### Valve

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
