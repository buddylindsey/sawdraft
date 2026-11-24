# Keep project supply and physical work separate from design undo

Version 3 stores project-specific supply confirmations, cumulative cut/assembled quantities, sourced operating reserves and a workshop instruction snapshot. Version 1/2 designs migrate to explicit measured-board purchasing so existing stock allocations and prices retain their meaning; new projects default to bulk board feet. Older schemas remain available to validate the original document before migration.

Design undo preserves orders, receipts, physical work and the last handoff. Explicit correction operations change those facts. Source fingerprints exclude status-only edits; original parts and partial quantities remain recorded when new dimensions supersede started work. A shared derived procurement reconciliation and build packet serve GUI and exports, avoiding competing copies of purchase, fabrication or readiness arithmetic.

Missing v3 hardwood configuration follows the bulk/unknown-price default, including new materials imported from AI-authored specifications. Explicit measured-mode entries preserve legacy intent. Catalog rendering edits a local draft and persists only real edits, so viewing settings cannot change purchasing semantics or handoff basis.
