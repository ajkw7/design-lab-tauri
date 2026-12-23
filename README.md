# design-lab-tauri

Design-language visualiser in [Tauri](https://tauri.app) 2. The webview gives it a real `backdrop-filter` blur, which [design-lab-iced](../design-lab-iced) cannot do. [design-lab-slint](../design-lab-slint) is the same app in Slint. Moved here from `axion-heip/examples/glass-tauri`.

## Quick start

```sh
cd src-tauri
cargo run
```

## Styles

- **Glass (10):** ultra-thin, thin, regular, thick, forced dark, forced light, clear, frosted, tinted, neon.
- **Other design languages (7):** neumorphic, brutalist, brutal pop, flat, material elevation, clay, terminal.
- **Native desktop (4):** macOS window, macOS sidebar, Windows 11 (Mica) and Windows acrylic, with traffic-light or caption-button chrome in the preview.
- **Live sliders** for the same values as design-lab-iced, plus the backdrop blur. Toggling dark/light keeps the sliders you moved. "Reset to preset" discards slider edits.
- **Saved styles:** name the live style to keep it for the next session.
- **Backdrops:** cards, orbs, stripes (animated) and solid. Non-glass presets switch to solid automatically.

## Saving and exporting

Saved styles are in `design-lab-tauri/styles.json` under `%APPDATA%` (Windows), `~/Library/Application Support` (macOS) or `$XDG_CONFIG_HOME`, by default `~/.config` (Linux). Each of the three apps has its own file. A file that is damaged or from a newer version is not loaded, and is copied to `.bak` before a new one is written.

**Copy as CSS** gives the declarations that paint the preview, blur included. **JSON** gives the slider values, plus the final `background` and `text` colours.

## Contrast

The preview shows the WCAG contrast ratio of its text, at its lowest over the colours of the current backdrop. With blur it also counts even mixes of two of those colours, and the saturation of the filter.

## Layout

- `dist/`: plain HTML, CSS and JavaScript with no build step. It sends each change to the Rust side and paints what comes back.
- `src-tauri/src/lib.rs`: the one command, `update`, and the view it returns.
- `src-tauri/src/model.rs` and `styles.rs`: the presets, state and saved styles, ported from design-lab-iced. They are the same files in design-lab-slint, so change both together.
- `src-tauri/src/toolkit.rs`: what differs from design-lab-slint.

## Testing

```sh
cd src-tauri
cargo clippy --all-targets -- -D warnings
cargo test
```

## License

Apache-2.0. See [LICENSE](LICENSE).
