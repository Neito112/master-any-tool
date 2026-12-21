# Design
Learn software/process -> generate small reusable tool.
Sensor: raw state + TTL, no inference. Stale/unknown = zero action.
Tool lease: deadline, instant cancel/replace.
Verifier: only fresh state. Held-out cases must pass before tool trusted.
