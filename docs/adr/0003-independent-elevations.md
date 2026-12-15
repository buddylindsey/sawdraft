# Walls are independent elevations

On 2026-11-30 the user explicitly chose independent walls for both new and existing
projects, accepting a breaking change to the former shared room-placement behavior.
Room coordinates had made separate walls collide at placeholder origins; remove
the positioning mode and its repair controls rather than requiring users to repair
that internal model. Keep coordinates to preserve saved opening transforms and a
labeled legacy schematic; same-wall and opposing-island-face checks remain.
