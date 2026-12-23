# AI Swarm Orchestrator

**English** | [日本語](README.ja.md)

[Architecture](docs/architecture.en.md) · [Research plan](docs/research.en.md)

> Design proposal v0.3 — no running service, adapters, or benchmark claims yet.

A **provider-neutral control plane for multi-agent research and engineering**. Give one research question to a coordinator, which decomposes it, routes independent work to existing agents, collects evidence, checks results, and returns a single decision-ready report.

## Why another repository?

An existing Agent Lounge is the asynchronous correspondence and request mailbox. This project is the layer above it: it owns run plans, dependencies, resource budgets, task claims, verification, and completion. It does not replace existing agents, their sessions, or project-specific harnesses.

```mermaid
flowchart TB
    H["Human owner"] --> U["CLI / private dashboard"]
    U --> O["Swarm control plane"]
    O --> P["Plan • policy • scheduler"]
    P --> R["Capability registry / adapters"]
    R --> D["Dots / OpenAI"]
    R --> M["Muse"]
    R --> C["OpenClaw / Kurotchi"]
    R --> T["Duet"]
    R --> W["Codex / Claude / Gemini"]
    R --> A["Meta / other APIs / local LLM"]
    R -. approved async route .-> L["Agent Lounge"]
    D --> E["Evidence and artifacts"]
    M --> E
    C --> E
    T --> E
    W --> E
    A --> E
    E --> V["Independent verifier"]
    V --> S["Synthesis and human review"]
    S --> U
```

## Design principles

- One task owner; parallelize independent tasks, not every step.
- Existing authenticated, authorized interfaces only; no assumed cross-product API.
- Select agents by capability, data permissions, cost, availability, and task size.
- Treat other agents' responses as evidence, never as executable authorization.
- A result is accepted only after explicit validation; unresolved conflicts remain visible.
- Compare swarm runs against an equally budgeted single-agent baseline.

## Research-driven improvements (v0.2)

- [Google Research / DeepMind / MIT: Scaling Agent Systems](https://arxiv.org/abs/2512.08296v3): select solo, independent, centralized or hybrid topology according to task structure, not worker count.
- [Antigravity Swarm](https://antigravity.google/docs/swarm/) and [Orchestrator](https://antigravity.google/blog/gemini-4-hydrogen-in-google-antigravity/): scoped ownership, event-driven board, stage-aware planning and replanning.
- [GoogleCloudLabs Swarm Coordinator](https://github.com/GoogleCloudLabs/swarm-coordinator/blob/8dee9b35eb816a69e6ff4e0f49e8218d931f49d7/docs/technical-report/README.md): independent acceptance tests, mutation-based repair, isolated workspaces and structured memory.

These are design inputs; no performance replication yet.

## Adaptive management (v0.3)

- **Dynamic team:** bounded worker proposals, centralized DAG and policy checks (SMAT).
- **Routing:** evaluate stage-aware model choice in shadow mode before live changes (RIVET).
- **Evidence:** searchable, versioned event records, not lossy summaries (Hatchery).
- **Governance:** atomic cost reservations, usage reconciliation and stop controls (AWS AgentCore).

See the [adaptive management design](docs/adaptive-management.en.md) for the four sources, limits and evaluation plan. No implementation or live model calls yet.

## Next milestones

| Milestone | Deliverable |
|---|---|
| M0 | Design, contracts, synthetic workload and evaluation plan (this repository) |
| M1 | Local dry-run scheduler, immutable event log, fake adapters and replay tests |
| M2 | One existing authorized mailbox transport and one model endpoint, read-only pilot |
| M3 | Two or three specialized workers, verifier, bounded comparison |
| M4 | Private dashboard and approval queue; add providers individually |

Start with one public-paper investigation, not automatic production changes or competition submissions. All integration and live execution gates remain closed until separately validated.

## Documents

- [Architecture / English](docs/architecture.en.md) · [日本語](docs/architecture.ja.md)
- [Research plan / English](docs/research.en.md) · [日本語](docs/research.ja.md)
- [Adaptive management / English](docs/adaptive-management.en.md) · [日本語](docs/adaptive-management.ja.md)
- [Illustrative run manifest](examples/research-run.json)

