#!/usr/bin/env python3
"""List native-UI interaction call sites for human review (not a Rust parser).

Run from any directory. CSV includes shared renderers and conditional/loop sites,
so its row count is neither a unique-widget count nor a manual-test claim.
Keyboard/canvas gestures and OS chrome also require the companion audit checklist.
"""
import argparse
import csv
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[1]
PATTERN = re.compile(
    r"\bself\s*\.\s*(?:button|length|optional_length|optional_hardware|edit_length|edit_optional|shopping_price_input|progress_count_editor|sink_check|catalog_search|catalog_remove_button)\s*\("
    r"|\bui\s*\.\s*(?:button|checkbox|text_edit_singleline|text_edit_multiline|selectable_value|selectable_label|color_edit_button_srgb|link|hyperlink_to|collapsing|menu_button|radio_value|interact|allocate_exact_size|allocate_rect|add|add_enabled)\s*\("
    r"|egui::(?:ComboBox::from_id_salt|CollapsingHeader::new|containers::menu::MenuButton::new)\s*\("
    r"|\b(?:choose_hardware|surface|price|choice_tile)\s*\("
)


def call_end(source, start):
    depth, quoted, escaped = 1, False, False
    for i in range(start, len(source)):
        char = source[i]
        if quoted:
            if escaped:
                escaped = False
            elif char == "\\":
                escaped = True
            elif char == '"':
                quoted = False
        elif char == '"':
            quoted = True
        elif char == "(":
            depth += 1
        elif char == ")":
            depth -= 1
            if not depth:
                return i + 1
    return len(source)


def inventory():
    paths = [ROOT / "src/ui.rs", *sorted((ROOT / "src/ui").glob("*.rs"))]
    for path in paths:
        source = path.read_text().split("#[cfg(test)]")[0]
        functions = list(re.finditer(r"\bfn\s+(\w+)\s*\(", source))
        for match in PATTERN.finditer(source):
            if re.search(r"\bfn\s*$", source[max(0, match.start() - 10):match.start()]):
                continue
            expression = re.sub(r"\s+", " ", source[match.start():call_end(source, match.end())])
            api = re.sub(r"\s+", "", match.group()).rstrip("(")
            if api in ("ui.add", "ui.add_enabled") and not re.search(
                r"Button|Checkbox|TextEdit|DragValue|Slider|RadioButton", expression
            ):
                continue
            if api in ("ui.interact", "ui.allocate_exact_size", "ui.allocate_rect") and not re.search(r"Sense::(?:click|drag)", expression):
                continue
            owner = next((f.group(1) for f in reversed(functions) if f.start() < match.start()), "?")
            # Container closures include their children; retain only their heading here.
            summary = expression.split("|ui|")[0].rstrip()
            yield {
                "file": str(path.relative_to(ROOT)),
                "line": source.count("\n", 0, match.start()) + 1,
                "function": owner,
                "api": api,
                "expression_excerpt": summary[:280],
            }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, help="Write CSV here; default is stdout")
    args = parser.parse_args()
    rows = list(inventory())
    stream = args.output.open("w", newline="") if args.output else sys.stdout
    try:
        writer = csv.DictWriter(stream, lineterminator="\n", fieldnames=["file", "line", "function", "api", "expression_excerpt"])
        writer.writeheader()
        writer.writerows(rows)
    finally:
        if args.output:
            stream.close()
    print(f"{len(rows)} interaction call sites; review evidence is recorded separately.", file=sys.stderr)


if __name__ == "__main__":
    main()
