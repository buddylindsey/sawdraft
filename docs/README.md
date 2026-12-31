# SawDraft documentation

Start with the guide for the job you are doing. The product workflow is **Design → Plans → Shopping**: plan the space visually, prepare cabinet/cut guides, then understand what to buy.

## 🚀 Start here

| I want to… | Read |
| --- | --- |
| Run the app and see what it does | [Project README](../README.md) |
| Set up a development checkout and verify a change | [Contributing](../CONTRIBUTING.md) |
| Build downloads or publish a version | [Releasing SawDraft](RELEASING.md) |
| Design a room or work through Plans/Shopping | [User guide](USER_GUIDE.md) |
| Find a working project to try | [Example projects](../examples/README.md) |
| Assign work to an agent | [Agent guidance](../AGENTS.md) and [role catalog](../.codex/agents/README.md) |
| Understand cabinet-building terminology | [Glossary](../GLOSSARY.md) |

## 🧭 Architecture and contracts

| Document | What it owns |
| --- | --- |
| [Construction](CONSTRUCTION.md) | Reference planes, supported recipes and source applicability |
| [Portable specifications](FORMAT.md) | Project/cabinet JSON, revisions, compatibility and AI handoff |
| [Cutting and purchasing](CUTTING.md) | Stock dimensions, grain, allocation and buying semantics |
| [Report ownership and publication](REPORTS.md) | Immutable report inputs, scope/purchase meaning, lazy calculations, packet paths and recovery |
| [Visual style](VISUAL_STYLE.md) | Shared appearance, controls and native/printed presentation rules |
| [ADR 0001: physical work and supply](adr/0001-project-work-facts.md) | Why physical facts survive design undo |
| [ADR 0002: accepted candidates](adr/0002-accepted-candidates.md) | Session ownership, preparation order, verification and preview binding |
| [ADR 0003: independent elevations](adr/0003-independent-elevations.md) | Why separate walls never collide and legacy coordinates are retained |
| [Project schema](../schema/project.schema.json) / [cabinet schema](../schema/cabinet.schema.json) | Current public document contracts; frozen older schemas live alongside them |
| [Future improvements](FUTURE_IMPROVEMENTS.md) | Unscheduled product ideas to refine before implementation |
| [Tickets](../TICKETS.md) | Detailed requirements and implementation history, including later refinements |

The contributor guide contains the [source-code map](../CONTRIBUTING.md#-find-the-right-code). Work from the current contracts and applicable later ticket decisions rather than reading the ticket archive as a single implementation plan.

## 🧪 Verification and known follow-ups

Run `make verify` from the repository root for the same automated checks as CI. Native screens and printed-document layout require their own inspection when changed.

| Record | Scope |
| --- | --- |
| [Test architecture review](TEST_ARCHITECTURE_REVIEW.md) | Current prioritized test-hardening recommendations and complete test-family map |
| [Architecture QA](ARCHITECTURE_QA.md) | Accepted-state, verification, preparation and shared sizing evidence |
| [Design / UI QA](SIMPLE_DESIGN_QA.md) | Native walkthroughs, UI regressions, dimensions and presentation |
| [DIY simplification QA](DIY_SIMPLIFICATION_QA.md) | Project navigation, recent files, assembled previews, bounded cutting and shopping cleanup |
| [Interactive-control audit](CONTROL_AUDIT.md) | Field/button inventory, necessity and placement decisions, fixes and coverage limits |
| [Expandable-options review](EXPANDABLE_OPTIONS_REVIEW.md) | Task-based menu placement, unnecessary expansions, reveal behavior and retained advanced controls |
| [Repeat-use audit](REPEAT_USE_AUDIT.md) | Same-project control reuse, growing lists, cancellation/retry, real Linux dialogs and fixes |
| [Island QA](ISLAND_QA.md) | Two-sided placement, top/end views, appliance anchoring and island-only collision checks |
| [File workflow QA](FILE_WORKFLOW_QA.md) | Dated December 2026 Open/recovery investigation and checks from that point in the workflow history |
| [File-workflow evidence index](FILE_WORKFLOW_EVIDENCE.md) | Parent #6 acceptance rows mapped to existing child tests/native evidence, with revisions, platforms and outstanding checks |
| [Save failure preservation QA](ISSUE117_SAVE_FAILURE_QA.md) | Issue #117 acceptance mapping, direct-launch regression and native retry/rescue evidence |
| [First-time-user audit](NOVICE_USABILITY_QA.md) | Exploratory native testing, beginner dead ends and prioritized follow-ups |
| [Construction QA](CONSTRUCTION_QA.md) | Approved DIY recipe, compatibility, native inspection and printed build evidence |
| [Workshop QA](WORKSHOP_QA.md) | Physical parts, cutting, procurement and packet checks |
| [Planning additions QA](PLANNING_ADDITIONS_QA.md) | Drawer layouts, upper stacks, countertop references and sinks |
| [Appliance QA](APPLIANCES_QA.md) | Opening types, installation inputs and schematic artwork |
| [Bookcase QA](BOOKCASES_QA.md) | Floor/above-base cases, shelves, modules, identities and saved contracts |
| [Crown QA](CROWN_QA.md) | Top-finish ownership, height reservation, drawings and trim requirements |

The remaining test-hardening item is cutting output versus original source demand. Raw prepared-result comparisons and the complete apron/support confirmation lifecycle now have regression coverage. The linked review defines the limits of each finding. QA records document checks run at a point in time; they are not a promise that all future revisions or physical installations are verified.

## 🎨 Design references

The [actual app screenshot](images/design.png) in the project README shows the native interface. These separate images are approved design concepts:

- [Walnut Shaker Design direction](design/simple-cabinet-designer-walnut-shaker.png)
- [Shopping](design/shopping-concept.png)
- [Cabinet guides](design/plans-concept.png)
- [Bookcases](design/bookcase-concept.png)
- [Crown profiles](design/crown-styles-concept.png)

Use the visual style guide and actual project geometry when implementing a concept. Illustrations and finish textures do not select purchasing materials or establish construction measurements.
