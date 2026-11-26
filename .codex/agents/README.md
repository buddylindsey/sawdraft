# Cabinet Designer custom agents

These project-scoped Codex roles support development and verification of Cabinet Designer.

| Agent | Model | Reasoning | Use it for |
| --- | --- | --- | --- |
| cabinet_construction | GPT-6 Luna | High | Bounded primary-source research and worked fit checks |
| cabinet_gui | GPT-6 Luna | High | Focused Rust GUI edits with explicit acceptance criteria |
| cabinet_workshop | GPT-6.1 Sol | Medium | Construction calculations, cutting, purchasing allocation, costs |
| cabinet_qa | GPT-6.1 Terra | Medium | Practical UI workflows, screenshots, rendered documents |
| cabinet_reviewer | GPT-6.1 Sol | Medium | Independent correctness/specification review of a fixed change |
| cabinet_architect | GPT-6.1 Sol | Medium | Domain/module boundaries, schema evolution, and expansion tradeoffs |
| cabinet_tdd | GPT-6.1 Sol | Medium | Behavioral test quality, test seams and scoped red-green-refactor work with the architect |

Read the repository-root AGENTS.md for shared project instructions. TICKETS.md remains the product specification; agent definitions do not replace it.

Each TOML file explicitly selects a model and reasoning level and requests concise output. Permissions and service tier remain those of the parent session. Read-only roles are instructed to avoid edits; that instruction is not a separate filesystem sandbox.

Project configuration defaults unspecified subagents to Luna/High and caps concurrently open subagents at two. Use one agent when tasks share state or contracts. A role file's explicit model/effort overrides these defaults. The coordinator supplies a compact task brief, acceptance criteria, file ownership for writers, and a fixed comparison point for review; agents need only the relevant ticket sections and context. The coordinator integrates changes and reports the result.

Routine work stays with Luna; visual testing uses Terra; calculation-heavy changes, architecture decisions, and independent review use Sol. Escalation rules live in AGENTS.md. Start roles only when their work is needed; defining these roles does not mean running all six. Required test/review workflows still apply.

The architecture role is advisory by default. AGENTS.md defines its triggers: significant domain/schema or cross-module changes, with small isolated edits handled directly. Its handoff should identify concrete maintenance risks and the smallest justified design; it does not authorize a broad rewrite.

These are cost-conscious starting assignments, not a measured performance benchmark or a hard spending cap. If a configured model is unavailable, report that fact and let the coordinator select an appropriate available model rather than silently falling back to an expensive parent. Configuration takes effect when the client loads it and can be superseded by client/managed settings; it does not change this running chat's model or speed. Role-file validation checks TOML and required fields; it is separate from the explicitly requested agent work.

For additional savings, select Standard speed in the client when available. Fast/Ultrafast consume more allowance or credits for the same model; the agent files cannot individually override the parent service tier.

Example requests:

- “Use cabinet_construction to verify the fridge-upper and built-in construction assumptions; return sources and missing data.”
- “Use cabinet_gui for the assigned TICKET-002 layout changes and cabinet_qa to verify the finished workflow.”
- “Have cabinet_reviewer review this change against TICKET-002 and the specified base commit.”
- “Have cabinet_architect review the appliance-opening and built-in-group design before implementation, including module ownership, JSON compatibility, and test seams.”

The TDD role inventories the test families, checks assertion/oracle quality and verifies that workflow tests exercise the intended Session boundary. Pair it with cabinet_architect for a suite audit; its instructions distinguish arithmetic fixtures from accepted-state workflow evidence. It proposes bounded follow-ups during review and writes tests only when assigned. Configuration follows the [official custom-agent schema](https://learn.chatgpt.com/docs/agent-configuration/subagents), checked 2026-11-26.

Example: “Have cabinet_tdd audit the tests with cabinet_architect; return architecture-aligned gaps and the smallest useful regressions before editing code.”

These files configure roles for Codex clients that support project custom agents. This setup does not start background agents or add AI features to the application. A client that has already loaded project configuration may need to reopen the project/session to discover new roles.

References checked 2026-11-22: [custom subagents](https://learn.chatgpt.com/docs/agent-configuration/subagents#custom-agents), [model selection](https://learn.chatgpt.com/docs/models), [credit pricing and speed multipliers](https://learn.chatgpt.com/docs/pricing), and [configuration settings](https://learn.chatgpt.com/docs/config-file/config-reference).
