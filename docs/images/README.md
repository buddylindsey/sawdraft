# Native app screenshot

`design.png` is an unmodified native screenshot of Cabinet Designer, captured on 2026-11-26 from the tracked crown/bookcase example. The project dimensions and names are illustrative.

Recreate it on a graphical desktop:

```sh
cargo run --locked -- --project examples/crown-styles.cabinet.json \
  --view elevation --snapshot docs/images/design.png
```

Use the contributor guide's virtual X display setup on a headless machine. This image shows the actual app; the approved mockups remain separately labeled under `docs/design/`.
