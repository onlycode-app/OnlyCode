# 0010: Match file icons by name

- Status: Accepted
- Date: 2026-12-27

## Context

Each file type, and folders with a special role, should have their own icon. The app first had four icon packs and a menu to choose one. Three of them were not ours, and they made the app, the code and the licenses heavier.

## Decision

The app has one set of icons, drawn for OnlyCode. It is in `assets/icons/explorer/`, with the SVG files and a `rules.json` that matches file and folder names to icons. Adding an icon needs no code.

The `icons` crate reads the rules and finds the icon of a name. `ui` draws it.

## Consequences

- The icons are part of the binary, and take about 7 MB.
- Users cannot choose other icons.
- Rules only use names, prefixes and suffixes. They cannot depend on the content of a file.
