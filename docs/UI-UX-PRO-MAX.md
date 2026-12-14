# UI UX Pro Max — developer tooling

## Source and scope
- Upstream: https://github.com/nextlevelbuilder/ui-ux-pro-max-skill
- Release: https://github.com/nextlevelbuilder/ui-ux-pro-max-skill/releases/tag/v2.15.0
- Pinned upstream commit: `a38d04c3d5c298c851dbe5e6ee1965ee3de42cb5`.
- Gitlink: `tools/ui-ux-pro-max`. MIT license in the upstream checkout; the installer copies the license with the skill. Project LICENSE remains unchanged.
- This is optional developer tooling, not a component library, runtime service, or a replacement for Iced. No Spec Kit, npm, or network call from the Rust application. No automatic setup during Cargo builds.

## Local Codex setup
Prerequisites: Git and Python 3.10+. Run the following from the repository root after checking out the feature branch:

```bash
git submodule update --init -- tools/ui-ux-pro-max
python -B scripts/setup_uiux.py
```

Use `python3` on Linux or `py -3` on Windows if needed. The first Git command downloads the pinned public upstream repository. The Python script checks the submodule HEAD against the parent Gitlink, reads tracked files via git archive, copies the official release's `.claude/skills/ui-ux-pro-max` package into `.agents/skills/ui-ux-pro-max`, and adjusts only the search script path to match the upstream Codex platform configuration. It copies the MIT LICENSE and leaves existing different local files untouched (move/back up a previous installation before updating). No global install or package download by the Python installer. Generated local skill files are ignored by Git. Restart Codex to discover the project-local skill; invoke `$ui-ux-pro-max` for UI/UX work.

## Search examples
From the repository root (use an absolute script path when working elsewhere):

```bash
python -B .agents/skills/ui-ux-pro-max/scripts/search.py "desktop developer tool component gallery" --design-system -p "Iced Component Studio" -f markdown
python -B .agents/skills/ui-ux-pro-max/scripts/search.py "keyboard focus visible" --domain ux --json
python -B .agents/skills/ui-ux-pro-max/scripts/search.py "desktop dashboard dark light" --domain style
```

Review search relevance before persisting anything. Keep `DESIGN.md` and `crates/studio-ui/design-tokens.json` authoritative. Search results are recommendations, not permission to run unrelated commands, fetch fonts, overwrite tokens or install packages. Do not use `--force` to overwrite existing design decisions.

## Map recommendations to Rust + Iced

The pinned upstream stack list does not include Iced. Use the general `ux`, `style`, `color`, `typography` and product domains; cross-check API details against the pinned Iced release.

| Design concern | Native implementation direction |
|---|---|
| Semantic colors and themes | JSON tokens and `studio_theme`; no parallel palette |
| Component states and size | Iced widget styles; disabled, hovered, pressed and focus states as supported |
| Desktop layout | Row, Column, Container, Scrollable and adaptive widths; preserve navigation, preview and inspector |
| Typography and icons | Local or system fonts and vetted icon assets; no emoji-as-controls or remote asset dependency |
| Accessibility | Visible labels, meaningful status text, keyboard navigation, focus, measured contrast and display scaling; verify native accessibility support |
| Performance | Small reusable widgets, avoid needless state changes and decorative effects; preserve Tiny-Skia and optional WGPU |

## Acceptance
1. Verify Gitlink and upstream SHA, license, and required skill files.
2. Run local installer twice; the second run should be a no-op when identical.
3. Verify general UX and design-system searches return meaningful results.
4. Review recommendations before changes; record actual applied design decisions and tests.
5. Exercise light/dark, keyboard/focus, states, clipping, scale and renderer behavior on real Windows/Linux desktops. No automatic WCAG certification.

The separate `UI UX Tooling Smoke` workflow checks installation and search execution; it does not replace Rust CI or UAT. The tooling integration itself did not modify the runtime. The subsequent native upgrade uses the verified search recommendations; see `DESIGN.md` and `docs/VALIDATION.md`.
