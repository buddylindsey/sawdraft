# Cabinet Designer agent guidance

## Source of truth

Read the applicable ticket in TICKETS.md before project work. TICKET-002 refines TICKET-001 where their requirements overlap; follow later explicit user decisions. Read relevant construction, format, cutting, and user documentation when that branch of the task needs it. Report conflicts rather than silently reducing required behavior.

## Visual consistency

For UI controls, elevation artwork or layout changes, read [docs/VISUAL_STYLE.md](docs/VISUAL_STYLE.md). Reuse the shared appearance tokens and verify the actual native screen at both documented window sizes.

## Project operations and evidence

Keep drawings, parts, hardware, cutting plans, purchases, costs, and saved JSON derived from one coherent project model. Preserve exact measurement semantics, stable physical identities, embedded profile revisions, and cut/assembled progress.

Use the project operations used by the GUI as the primary integration-testing seam. Verify expected dimensions and quantities against independently worked examples or manufacturer data. Add UI checks for selection, editing, scope visibility, and the beginner workflow. Inspect rendered documents when their layout changes. Distinguish checks actually run from proposed checks.

For construction or hardware rules, record the exact source, product/profile applicability, calculation, and missing facts. Competitor software documentation supports workflow ideas; manufacturer or construction evidence supports physical dimensions and readiness. Keep unsupported construction provisional.

## Delegation and ownership

Project custom roles live in .codex/agents/*.toml; the adjacent README describes their use. When the user requests delegation or an applicable skill calls for it, choose roles by task and use only the concurrency the environment permits.

The coordinating agent owns integration, shared-model changes, ticket status, and the user-facing result. Assign implementation agents explicit file ownership and acceptance criteria. Coordinate edits to shared model, application, schema, or report contracts before parallel writes. Research, QA, and independent review return evidence to the coordinator.

Agents inherit the current session's permissions. If a delegated action needs unavailable approval, report the exact pending operation to the coordinator instead of waiting indefinitely or attempting another route around permissions.

## Architecture stewardship

The coordinator consults cabinet_architect before implementing a new shared domain concept, a public project/cabinet schema or migration change, or a feature that crosses GUI, application operations, and calculation/report boundaries. Request a focused architecture follow-up when implementation exposes duplicated rules, circular dependencies, or unclear ownership that materially affects the change. Workers flag these triggers to the coordinator rather than starting nested agents.

Skip a separate architecture review for isolated UI wording, styling, documentation, or a local fix that preserves existing contracts. The architect provides evidence, boundaries, tradeoffs, compatibility considerations, and incremental recommendations; the coordinator integrates the decision. Use existing architecture records when present and record consequential accepted decisions when warranted. This consultation complements required correctness review and QA rather than repeating them.

## Cost-aware agent use

Choose the smallest sufficient execution path. Handle a simple edit or command in the coordinating thread when delegation would duplicate setup; custom roles are available on demand, not a checklist to run for every task.

Role TOML files select task-specific models and reasoning. The project default for otherwise unspecified subagents is GPT-6 Luna at high effort. This does not change the main chat's active model or speed tier. A role's explicit settings take precedence over the project subagent defaults.

For each delegation provide a compact brief: relevant ticket sections, current decisions, named files, input/expected output, and completion criteria. Use a fresh bounded context when supported rather than copying the whole conversation. Reuse existing source evidence and test results where still applicable.

Use at most two concurrent subagents; use one for tightly coupled work. Agent count is a concurrency limit, not a spending cap. Subagents return concise evidence and avoid nested delegation unless specifically assigned.

Escalate Luna work to a focused Sol task for a demonstrated capability mismatch: conflicting technical evidence, cross-module architecture or migration, numerical correctness beyond the assigned check, or two failed approaches with a reproducible remaining problem. Return partial evidence first instead of repeatedly restarting the same attempt. Resolve the task through the coordinator; this rule does not waive acceptance criteria.

Use higher reasoning only for the unresolved issue. Astra-class models and max/ultra effort require an explicit user request for that escalation. Apply required testing/review workflows, but avoid repeating the same investigation or unchanged successful checks across several agents. Run independent review after a coherent change passes its implementation checks, and re-review only changed risk areas after fixes.

Keep budget claims factual: report models and checks used; claim measured savings only when actual comparable usage is available. These settings are routing preferences, not a hard credit/token cap. Prefer Standard speed in the client when available for cost-sensitive work; role files inherit the parent's service tier.

## Completion and scope

Read git status before editing and preserve existing uncommitted work. Keep work inside the assigned scope. Complete required checks and resolve concrete regressions before reporting completion; leave unfinished ticket statuses accurate.

Use local files for project work. Deployment, external sharing, and messages to other people require explicit authorization. Custom agents help develop and verify this application; they are not an embedded AI feature in the cabinet-design product.
