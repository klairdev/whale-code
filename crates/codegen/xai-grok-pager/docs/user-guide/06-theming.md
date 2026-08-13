# Theming and Appearance

Whale's native visual system is oceanic, restrained, and built for long coding
sessions.

## Native themes

| Theme | Value | Character | Truecolor required |
|---|---|---|---|
| Abyss | `abyss` | near-black navy, deep blue, bioluminescent cyan, coral errors | no |
| Pearl | `pearl` | cool daylight companion to Abyss | no |

Additional inherited themes remain available: `tokyonight`,
`rosepine-moon`, and `oscura-midnight`. They require truecolor.

Open the live picker:

```text
/theme
```

Or configure:

```toml
[ui]
theme = "abyss"
```

`auto` maps dark appearance to Abyss and light appearance to Pearl:

```toml
[ui]
theme = "auto"
auto_dark_theme = "abyss"
auto_light_theme = "pearl"
```

Environment overrides:

```sh
WHALE_THEME=pearl whale
WHALE_APPEARANCE=dark whale
```

`LC_WHALE_THEME` and `LC_WHALE_APPEARANCE` are useful through SSH when
accepted by the server.

## Terminal capability

Whale detects truecolor, 256-color, 16-color, and monochrome terminals. Abyss
and Pearl quantize deliberately for limited palettes; truecolor-only themes
are hidden when they would become unreadable.

`NO_COLOR` disables color. Run:

```sh
whale doctor
```

to inspect color and terminal support.

## Render modes

- **fullscreen** uses an alternate-screen TUI with panes, modals, and rich
  navigation.
- **minimal** commits finished blocks to native terminal scrollback and pins
  only the active turn/composer.

Switch without losing the conversation:

```text
/minimal
/fullscreen
```

Or set the default:

```toml
[ui]
screen_mode = "minimal"
```

## Design tokens

Abyss uses:

- terminal canvas `#03070B`;
- primary surface `#08141F`;
- raised/highlight surface `#10263A`;
- primary text `#E7F5FF`;
- DeepSeek blue `#4C8DFF`;
- bioluminescent cyan `#27D3FF`;
- success `#57E3B4`; and
- error/urgent coral `#FF6B7A`.

Semantic roles, not arbitrary decoration, determine color. Motion is reserved
for active thinking, tool progress, permission attention, and state changes.
