# Afterword Theme

The visual system for Afterword's Tauri menu-bar app (React + TypeScript + Vite + shadcn/ui + Tailwind v4). Read this before building any screen. Values here are the source of truth; `resources/css/app.css` implements them.

## 1. Visual Theme & Atmosphere

An afterword is the note written after the main text, so the app should feel like **marginalia**: a quiet, paper-toned notebook that sits beside your meetings rather than a dashboard that competes with them. Surfaces are warm off-white paper (`#FAF9F6`) with near-black ink (`#1C1B19`), one fountain-pen blue accent (`#2C55C9`), and almost no shadow: the macOS window and popover supply depth, the app supplies content. Density is native-Mac: 13px body text, 4px grid, hairline borders (`#E6E2DA`). The one signature element is the **timestamp chip** (`02:11`, in mono): every generated item carries one, because every claim must be checkable against the transcript. The second is the **privacy badge**: whether a meeting's outputs were written locally or by a cloud model is always visible, never buried.

**Key Characteristics:**
- Warm paper neutrals instead of cold gray: Paper `#FAF9F6`, Hairline `#E6E2DA`, Graphite `#68645D`
- One accent only, Fountain Ink `#2C55C9`, used for primary actions, selection, focus and links; never decorative
- System fonts (SF Pro / SF Mono) at native macOS sizes so the app feels like part of the OS
- Timestamp chips in mono on every item, linking back to `start_ms`
- Privacy badges: Moss `#2D7048` for Local, Amber `#A3540A` for Cloud + model name
- Flat cards separated by hairlines, not shadows; radius 8px, popover 12px
- Follows the system light/dark setting; both palettes pass WCAG AA (≥ 4.5:1) for all text
- Copy is the primary action: every output has a one-click copy, because the outputs get pasted elsewhere

---

## 2. Color Palette & Roles

Every text color below was checked for contrast against both background and card (ratios in brackets).

### Surfaces
- **Paper** (`#FAF9F6` light / `#161514` dark): `--background`, window and popover background
- **Sheet** (`#FFFFFF` / `#1F1E1C`): `--card`, `--popover`, output cards, inputs, menus
- **Shelf** (`#F2F0EB` / `#1B1A18`): `--muted`, sidebar, code/prompt editor background, empty states
- **Hairline** (`#E6E2DA` / `#302E2A`): `--border`, `--input`, every divider and card edge

### Text
- **Ink** (`#1C1B19` / `#EDEAE4`): `--foreground`, titles and body [16.4 / 15.2]
- **Graphite** (`#68645D` / `#A39E95`): `--muted-foreground`, metadata, captions, "Them" speaker label [5.6 / 6.9]

### Accent
- **Fountain Ink** (`#2C55C9` / `#86A2F2`): `--primary`, `--ring`, primary buttons, selected row marker, links, focus rings [6.1 / 7.4]
- **Primary button text** (`#FFFFFF` / `#161514`): `--primary-foreground`. Dark mode uses dark text on the light accent (7.4:1); white on `#86A2F2` fails (2.5:1).
- **Ink Wash** (`#EAEFFB` / `#232A3D`): `--accent`, selected-row background, timestamp chip hover. Accent text on it: 5.6 / 5.8.

### Status & privacy
- **Moss / Local** (`#2D7048` / `#6CC08E`): "Local" privacy badge, success toasts [5.7 / 8.3]
- **Amber / Cloud** (`#A3540A` / `#E9A657`): "Cloud · claude-haiku-5-5" badge, "will send transcript" notices [5.2 / 8.7]
- **Brick** (`#B42318` / `#F07A6E`): `--destructive`, errors, failed runs, "Reset prompt" confirm [6.2 / 6.7]

### Ownership markers
- **Mine**: 2px left bar in Fountain Ink (`#2C55C9` / `#86A2F2`)
- **Theirs**: 2px left bar in Hairline-strong (`#CFCAC0` / `#45423C`), owner name in Graphite

---

## 3. Typography Rules

### Font Family
- **Primary**: `-apple-system, BlinkMacSystemFont, "SF Pro Text", "Helvetica Neue", sans-serif` (SF Pro switches to Display optical size at 20px+ automatically)
- **Mono**: `ui-monospace, "SF Mono", Menlo, monospace`, for timestamps, model ids, prompt editor
- `font-feature-settings: "tnum"` on timestamps, durations and counts so columns don't jitter
- No web fonts: nothing to load, and the app looks like macOS

### Hierarchy

| Role | Font | Size | Weight | Line Height | Letter Spacing | Notes |
|------|------|------|--------|-------------|----------------|-------|
| Window title | SF Pro | 20px | 600 | 1.25 | -0.01em | Meeting title in the main window |
| Section heading | SF Pro | 15px | 600 | 1.33 | 0 | "Action items", "Decisions" |
| Card title | SF Pro | 13px | 600 | 1.38 | 0 | Story draft titles, chapter names |
| Body | SF Pro | 13px | 400 | 1.5 | 0 | Item text, summaries, email draft |
| Body strong | SF Pro | 13px | 500 | 1.5 | 0 | Owner names, "Mine" heading |
| Row title | SF Pro | 13px | 500 | 1.3 | 0 | Meeting row in list and popover |
| Metadata | SF Pro | 12px | 400 | 1.33 | 0 | Date, app, duration under a row |
| Caption / label | SF Pro | 11px | 500 | 1.27 | 0.02em | Form labels, badge text, uppercase-free |
| Timestamp chip | SF Mono | 11.5px | 500 | 1 | 0 | `02:11`, tabular numbers |
| Prompt editor | SF Mono | 12px | 400 | 1.55 | 0 | System prompt textarea |
| Email draft | SF Pro | 13px | 400 | 1.6 | 0 | Slightly looser for paste-ready prose |

### Principles
- Hierarchy comes from weight (400/500/600) and color (Ink vs Graphite), not from size jumps; most of the app is 13px.
- Never use all-caps labels or letter-spaced headings; they read as web-app, not Mac.
- Mono only where the content is machine-shaped: times, ids, prompts.
- Transcript quotes (when shown) use Body in Graphite with a Hairline left border, never italics.

---

## 4. Component Stylings

Built from shadcn/ui primitives, restyled with the tokens above. Default control height 28px (macOS regular); popover rows 44px.

### Buttons

**Primary**
- Background: `#2C55C9` / `#86A2F2`; text `#FFFFFF` / `#161514`, 13px 500
- Padding: `0 12px`, height 28px, radius 6px, no border
- Hover: background darkens 8% (`#2549B0` / `#9DB3F5`); Active: darkens 14%
- Focus: 2px ring `#2C55C9` at 2px offset on Paper
- Use: one per view at most: "Run", "Save prompt"

**Secondary**
- Background: `#FFFFFF` / `#1F1E1C`; text Ink; border 1px Hairline; radius 6px; height 28px
- Hover: background Shelf (`#F2F0EB` / `#262522`)
- Use: "Copy all", "Open transcript", "Reset to built-in"

**Ghost / icon**
- Transparent; icon 16px in Graphite; 28×28 hit area; radius 6px
- Hover: Shelf background, icon turns Ink
- Use: per-item copy, row overflow menu

**Destructive**
- Text Brick on transparent; confirm step uses Brick background with white text (`#B42318`, 6.6:1)
- Use: "Reset prompt", "Delete outputs" (never touches Hex's folder)

**Disabled**: 45% opacity, no hover, `cursor: default`.

### Cards & Containers
- Background: Sheet `#FFFFFF` / `#1F1E1C`
- Radius: 8px (gently rounded, matching macOS grouped lists)
- Shadow: none
- Border: 1px Hairline `#E6E2DA` / `#302E2A`
- Header: 12px 16px padding, Section heading + right-aligned Copy button
- Body: items separated by 1px Hairline, 10px 16px padding per item
- Hover state: none on the card; rows inside get Shelf on hover

### Timestamp Chip (signature)
- SF Mono 11.5px 500, tabular numbers, text Fountain Ink
- Background transparent; radius 4px; padding `1px 5px`
- Hover: Ink Wash background; click opens the transcript at that `start_ms`
- Accessible name: "Jump to 2 minutes 11 seconds"

### Privacy Badge
- Height 20px, radius 10px (pill), padding `0 8px`, 11px 500
- Local: text Moss, background Moss at 10% opacity, leading 6px dot
- Cloud: text Amber, background Amber at 10%, label `Cloud · claude-haiku-5-5`
- Shown on every meeting header and next to the Run button

### Action Item Row
- 2px left ownership bar (Mine = Fountain Ink, Theirs = `#CFCAC0`)
- Line 1: timestamp chip, owner (Theirs only, Body strong), item text (Body)
- Line 2 (if due): `Due Friday` in Metadata Graphite
- Ghost copy button appears on hover/focus at the right edge

### Inputs & Forms
- Text input / select: height 28px, Sheet background, 1px Hairline border, radius 6px, 13px text, padding `0 8px`
- Focus: border Fountain Ink + 2px ring at 25% opacity (`rgba(44, 85, 201, 0.25)`)
- Model select: shadcn `Select`; each option shows the model id in mono plus a cost hint in Graphite ("cheapest", "balanced", "most capable")
- Prompt editor: Shelf background, SF Mono 12px, min-height 240px, resizable vertically; status line below: `Custom prompt` / `Built-in prompt` + "Reset to built-in"
- Toggle (e.g. "Allow cloud for this app"): shadcn `Switch`, track Fountain Ink when on

### Navigation
- **Menu-bar popover** (380 × 560, radius 12px, native vibrancy): header with app name + privacy badge; list of recent meetings (44px rows: title, metadata line, generator ticks); footer with "Open Afterword" and settings gear
- **Main window** (min 760 × 520): left sidebar 240px on Shelf with meetings grouped by day; content area with meeting header, generator tabs, and output cards
- **Generator tabs**: shadcn `Tabs`, underline style: 2px Fountain Ink underline on active, Graphite text on inactive, no pill backgrounds
- **Settings**: shadcn `Sheet` or a separate small window with sections Model, Prompts, Privacy, Storage

### Toasts
- Bottom-right in main window, top in popover; Sheet background, Hairline border, 8px radius; one line, auto-dismiss 3s; "Copied" toasts 1.5s

---

## 5. Layout Principles

### Spacing System
- Base unit: 4px
- Scale: 4, 8, 12, 16, 20, 24, 32, 48
- Inside cards: 12px vertical / 16px horizontal; between cards: 16px; page padding: 24px (main window), 12px (popover)

### Grid & Container
- Main window: sidebar 240px fixed + fluid content, content max-width 720px for readable line length
- Popover: single column, fixed width 380px
- Output cards stack vertically; never multi-column

### Whitespace Philosophy
- Whitespace separates meaning (meeting → generator → item), hairlines separate items; never use both a border and a large gap for the same boundary.

### Border Radius Scale
- 4px: timestamp chips, small tags
- 6px: buttons, inputs, selects
- 8px: cards, menus, toasts
- 10px: pills (privacy badge)
- 12px: popover and settings window corners (match macOS)

---

## 6. Depth & Elevation

| Level | Treatment | Use |
|-------|-----------|-----|
| 0 Flat | No shadow, Hairline border | Cards, sidebar, inputs |
| 1 Menu | `0 4px 16px rgba(28, 27, 25, 0.10), 0 0 0 1px rgba(28, 27, 25, 0.06)` | Dropdowns, select menus, toasts |
| 2 Native | macOS window/popover shadow + vibrancy (Tauri `windowEffects`) | The popover and windows themselves |

Dark mode Level 1: `0 4px 16px rgba(0, 0, 0, 0.45), 0 0 0 1px rgba(255, 255, 255, 0.06)`.

**Shadow Philosophy:** depth belongs to the OS; inside the app everything is paper on paper, and only floating menus lift.

---

## 7. Do's and Don'ts

### Do
- Put a timestamp chip on every generated item and make it open the transcript at `start_ms`
- Show the privacy badge (Moss `#2D7048` Local / Amber `#A3540A` Cloud + model id) on every meeting and next to Run
- Use Fountain Ink `#2C55C9` for exactly one primary action per view
- Keep body text 13px Ink `#1C1B19`; use Graphite `#68645D` for anything secondary
- Give every output card a Copy button and every item a hover copy
- Separate items with 1px Hairline `#E6E2DA`, not spacing alone
- Follow the system appearance; test both palettes
- Respect `prefers-reduced-motion`: no motion beyond 150ms opacity fades

### Don't
- Don't add gradients, glows, glassmorphism inside cards, or a second accent color
- Don't use shadows on cards (Level 0 only); shadows are for floating menus
- Don't put white text on the dark-mode accent `#86A2F2` (2.5:1); use `#161514`
- Don't use all-caps or letter-spaced labels, or text below 11px
- Don't hide cloud usage: never send a transcript without the Amber badge visible in that view
- Don't use Brick `#B42318` for anything except errors and destructive actions
- Don't use emoji or illustration in the UI; icons are Lucide 16px stroke 1.5
- Don't animate list items on load; meetings appear instantly

---

## 8. Responsive Behavior

Desktop windows, not web breakpoints; sizes are window widths.

### Breakpoints
| Name | Width | Key Changes |
|------|-------|-------------|
| Popover | 380px fixed | Single column, rows only, no tabs; opening a meeting opens the main window |
| Compact window | 520–759px | Sidebar collapses to a toggle (`⌘\`); content full width |
| Regular window | ≥ 760px | Sidebar 240px + content (max 720px) |

### Touch Targets
- Pointer-first app: minimum 28×28px hit area for every control; popover rows 44px tall

### Collapsing Strategy
- Sidebar collapses before content shrinks; card padding stays 16px; long titles truncate with ellipsis on one line and show the full title in a tooltip

---

## 9. Agent Prompt Guide

### Quick Color Reference
```
Background:        Paper        #FAF9F6  (dark #161514)
Card / popover:    Sheet        #FFFFFF  (dark #1F1E1C)
Muted surface:     Shelf        #F2F0EB  (dark #1B1A18)
Border:            Hairline     #E6E2DA  (dark #302E2A)
Text:              Ink          #1C1B19  (dark #EDEAE4)
Secondary text:    Graphite     #68645D  (dark #A39E95)
Primary / focus:   Fountain Ink #2C55C9  (dark #86A2F2, text on it #161514)
Selected bg:       Ink Wash     #EAEFFB  (dark #232A3D)
Local:             Moss         #2D7048  (dark #6CC08E)
Cloud:             Amber        #A3540A  (dark #E9A657)
Error:             Brick        #B42318  (dark #F07A6E)
```

### shadcn/ui tokens (`resources/css/app.css`)

Keep shadcn's own `@theme inline` block (it maps `--color-*` and the radius scale to these variables) and add the two custom colors to it. shadcn switches themes with a `.dark` class (`@custom-variant dark (&:is(.dark *))`), so `app.tsx` toggles `.dark` on `<html>` from `matchMedia("(prefers-color-scheme: dark)")` to follow the system. With `--radius: 0.5rem` the scale gives `rounded-lg` 8px (cards), `rounded-md` ~6px (buttons, inputs), `rounded-sm` ~5px (chips).
```css
:root {
  --background: #FAF9F6; --foreground: #1C1B19;
  --card: #FFFFFF; --card-foreground: #1C1B19;
  --popover: #FFFFFF; --popover-foreground: #1C1B19;
  --primary: #2C55C9; --primary-foreground: #FFFFFF;
  --secondary: #F2F0EB; --secondary-foreground: #1C1B19;
  --muted: #F2F0EB; --muted-foreground: #68645D;
  --accent: #EAEFFB; --accent-foreground: #2C55C9;
  --destructive: #B42318;
  --border: #E6E2DA; --input: #E6E2DA; --ring: #2C55C9;
  --local: #2D7048; --cloud: #A3540A;
  --radius: 0.5rem;
  --sidebar: #F2F0EB; --sidebar-foreground: #1C1B19;
  --sidebar-primary: #2C55C9; --sidebar-primary-foreground: #FFFFFF;
  --sidebar-accent: #EAEFFB; --sidebar-accent-foreground: #2C55C9;
  --sidebar-border: #E6E2DA; --sidebar-ring: #2C55C9;
}
.dark {
  --background: #161514; --foreground: #EDEAE4;
  --card: #1F1E1C; --card-foreground: #EDEAE4;
  --popover: #1F1E1C; --popover-foreground: #EDEAE4;
  --primary: #86A2F2; --primary-foreground: #161514;
  --secondary: #1B1A18; --secondary-foreground: #EDEAE4;
  --muted: #1B1A18; --muted-foreground: #A39E95;
  --accent: #232A3D; --accent-foreground: #86A2F2;
  --destructive: #F07A6E;
  --border: #302E2A; --input: #302E2A; --ring: #86A2F2;
  --local: #6CC08E; --cloud: #E9A657;
  --sidebar: #1B1A18; --sidebar-foreground: #EDEAE4;
  --sidebar-primary: #86A2F2; --sidebar-primary-foreground: #161514;
  --sidebar-accent: #232A3D; --sidebar-accent-foreground: #86A2F2;
  --sidebar-border: #302E2A; --sidebar-ring: #86A2F2;
}
@theme inline {
  /* added to shadcn's generated block */
  --color-local: var(--local);
  --color-cloud: var(--cloud);
  --font-sans: -apple-system, BlinkMacSystemFont, "SF Pro Text", "Helvetica Neue", sans-serif;
  --font-mono: ui-monospace, "SF Mono", Menlo, monospace;
}
```

### Example Component Prompts
- "Build an action-items card: Sheet `#FFFFFF` background, 1px `#E6E2DA` border, 8px radius, no shadow. Header 12px 16px padding with 'Action items' in 15px/600 Ink `#1C1B19` and a secondary 28px Copy button. Two groups, 'Mine' and 'Theirs' (13px/500). Each row 10px 16px padding, 1px `#E6E2DA` divider, 2px left bar (`#2C55C9` for Mine, `#CFCAC0` for Theirs), a mono 11.5px timestamp chip in `#2C55C9`, owner in 13px/500, item text 13px/400, and 'Due Friday' in 12px `#68645D` underneath."
- "Build the menu-bar popover: 380px wide, Paper `#FAF9F6`, 12px corners, 12px padding. Header: 'Afterword' 13px/600 and a privacy pill (20px tall, 10px radius, 11px/500, Amber `#A3540A` text on 10% Amber, label 'Cloud · claude-haiku-5-5'). Rows 44px: title 13px/500 Ink, metadata 12px `#68645D` ('Today 14:31 · Google Meet · 32m'), and a check icon per finished generator. Hover row: `#F2F0EB`."
- "Build the Model settings section: label 11px/500 `#68645D`, shadcn Select 28px high, 6px radius, 1px `#E6E2DA` border; options show the model id in SF Mono 12px with a `#68645D` hint ('cheapest', 'balanced', 'most capable'). Below it, an Amber `#A3540A` note at 12px: 'Claude models send the transcript to Anthropic.'"
- "Build the prompt editor: Shelf `#F2F0EB` textarea, SF Mono 12px/1.55, 1px `#E6E2DA` border, 8px radius, min-height 240px. Status line under it: 'Custom prompt' in 12px `#68645D`, a secondary 'Reset to built-in' button, and a primary 'Save prompt' button in `#2C55C9` with white text."
- "Build generator tabs: shadcn Tabs, underline style. Active tab 13px/500 Ink `#1C1B19` with a 2px `#2C55C9` underline; inactive 13px/400 `#68645D`; no backgrounds; 1px `#E6E2DA` baseline under the tab row."

### Iteration Guide
1. Every item has a timestamp chip; if a design drops it, the design is wrong.
2. Cloud usage is always visible (Amber badge with the model id).
3. One accent, `#2C55C9`, one primary button per view.
4. 13px is the default size; hierarchy comes from weight and Ink vs Graphite.
5. Hairlines and paper, not shadows and gradients.
6. Copy is always one click away.
7. Match macOS: system fonts, 28px controls, native vibrancy for windows.
8. Check both light and dark; dark-mode primary buttons use `#161514` text.
