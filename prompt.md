# UE ↔ Web Control Middleware — Agent Coding Prompt

You are a senior Rust systems engineer.

Implement a real-time control middleware that bridges Unreal Engine and a web dashboard.

---

## 1. Architecture

```
Unreal Engine ⇄ UDP (send 37002 / receive 37001) ⇄ Rust Middleware ⇄ WebSocket ⇄ Web Dashboard
```

- Web dashboard served on HTTP port 39090
- Split UDP ports for UE communication
- Communication frequency: 10Hz (100ms tick)
- All UDP messages are JSON, distinguished by the `"type"` field

---

## 2. UDP Protocol

### 2.1 State Message (Unreal → Middleware)

```json
{
  "type": "state",
  "seq": 2001,
  "ts": 1713086400000,
  "gps": [37.4905204, 127.009824, 20.0],
  "rot": [0.0, 0.0, 0.0]
}
```

| Field | Type | Description |
|---|---|---|
| type | string | Always `"state"` |
| seq | u32 | Monotonically increasing sequence number |
| ts | u64 | Unix timestamp (milliseconds) |
| gps | [f64, f64, f64] | Latitude, Longitude, Altitude |
| rot | [f32, f32, f32] | Yaw, Pitch, Roll |

Rules:
- Trust Unreal data unconditionally. No validation or transformation.
- Store only the latest snapshot (overwrite on every receive).
- Unreal handles GPS ↔ world coordinate conversion via its Georeferencing system.

---

### 2.2 Input Message (Middleware → Unreal)

```json
{
  "type": "input",
  "seq": 3001,
  "ts": 1713086400100,
  "move": [0, 1, 0],
  "rotate": [1, 0, 0]
}
```

| Field | Type | Description |
|---|---|---|
| type | string | Always `"input"` |
| seq | u32 | Monotonically increasing sequence number |
| ts | u64 | Unix timestamp (milliseconds) |
| move | [i8, i8, i8] | x (forward/back), y (right/left), z (up/down) |
| rotate | [i8, i8, i8] | yaw, pitch, roll |

Rules:
- All values are digital: `-1`, `0`, or `1` only.
- Send latest input state every 100ms regardless of change.
- Stateless snapshot per tick (no delta, no queuing).
- Physics and motion calculation are handled entirely by Unreal Engine.

---

## 3. Middleware Responsibilities

### udp_server.rs
- Bind to UDP port 37002 for state messages
- Receive incoming JSON packets
- Route by `"type"` field (`"state"` → state_manager)

### state_manager.rs
- Store only the latest state snapshot
- Thread-safe via `Arc<RwLock<...>>`
- No history, no queue

### input_manager.rs
- Maintain current input state (`move`, `rotate`)
- Accept updates from WebSocket handler
- Expose current state to the UDP sender tick loop

### websocket_server.rs
- Accept WebSocket connections (multiple clients allowed)
- On each state update: broadcast latest state to all connected clients
- Receive input messages from clients → forward to input_manager

### main.rs (tick loop)
- Fixed 100ms interval
- Read current input state from input_manager
- Serialize and send via UDP to Unreal Engine (port 37001)
- Increment seq on each send

---

## 4. Web Dashboard

Technology: **Plain HTML + JavaScript (no frameworks)**

### 4.1 State Display

Render a table with the following fields, updated in real time via WebSocket:

| Field | Source |
|---|---|
| Latitude | gps[0] |
| Longitude | gps[1] |
| Altitude | gps[2] |
| Yaw | rot[0] |
| Pitch | rot[1] |
| Roll | rot[2] |

### 4.2 Keyboard Input Mapping

| Key | Action | Value |
|---|---|---|
| W | move.x | +1 |
| S | move.x | -1 |
| A | move.y | +1 |
| D | move.y | -1 |
| Q | move.z | -1 |
| E | move.z | +1 |
| Arrow Left | rotate.yaw | -1 |
| Arrow Right | rotate.yaw | +1 |
| Arrow Up | rotate.pitch | +1 |
| Arrow Down | rotate.pitch | -1 |
| PageUp | rotate.roll | +1 |
| PageDown | rotate.roll | -1 |

### 4.3 Input Handling

- `keydown` → set corresponding axis to its mapped value
- `keyup` → reset corresponding axis to `0`
- Maintain full input state object client-side
- Send input state to middleware via WebSocket on every state change (keydown / keyup)
- Do NOT send on timer; send only on state change

### 4.4 WebSocket Behavior

- Auto-reconnect on disconnect
- On each incoming state message: overwrite displayed values (no interpolation)
- Ignore out-of-order packets using `seq` field

---

## 5. Constraints

- No authentication
- Single Unreal Engine instance assumed
- No interpolation
- No physics or coordinate transformation in middleware
- No persistence

---

## 6. Deliverables

### Rust Project (tokio-based async runtime)

```
src/
├── main.rs
├── udp_server.rs
├── websocket_server.rs
├── state_manager.rs
└── input_manager.rs
```

### Web Static Files

```
static/
├── index.html
└── app.js
```

Static files must be served by the Rust middleware via HTTP.

---

## 7. Quality Requirements

- Deterministic behavior: no undefined state, no race conditions
- Minimal latency: target end-to-end < 300ms
- Stability: handle WebSocket disconnect/reconnect gracefully
- Simplicity: avoid over-engineering; correctness over optimization
