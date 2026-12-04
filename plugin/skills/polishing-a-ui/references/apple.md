# Look and feel on Apple platforms

How the habits in `SKILL.md` are built with AppKit, UIKit, SwiftUI and Core Animation. Read it when the project's interface uses any of them.

The values come from Rex 1.0.0 (build 2275) by Superlogical, a terminal multiplexer for macOS and iOS, measured on macOS 27.2 from its running windows' Core Animation layers and its shipped bundle in December 2026. Rex is the most polished Mac app the Workbench owner uses. Treat each value as a default to show the human, with its reason, never as a decision. The iOS app was not measured; on iOS, apply the same rules through UIKit and SwiftUI.

## Which framework draws what

Fit the project's existing architecture first. Where it leaves the choice open, Rex's split is a sound default:

| Surface                                                                                              | Rex builds it with                                                                                |
| ---------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| Chrome that animates or redraws often, or needs pixel control (tab bars, panes, toolbars, list rows) | AppKit or UIKit views backed by Core Animation layers, hosted in SwiftUI where the app is SwiftUI |
| Forms, settings, onboarding pages, sheets                                                            | SwiftUI                                                                                           |
| Switches, steppers, segmented controls, menus, alerts, pop-up buttons                                | Stock controls                                                                                    |

Frequently redrawn text in chrome (titles, palette rows) can be drawn into one layer in `draw(_:)` rather than built from many text views.

## Surfaces

Build a surface from separate planes, bottom to top, each with its own color, opacity, blend mode and corner geometry:

1. Shadow: a layer with an explicit `shadowPath`, masked by an even-odd shape larger than the surface so the shadow shows only outside it.
2. Fill: the surface color.
3. Material: `NSGlassEffectView` or a visual effect view, with the same corner radius, where the style uses one.
4. Strokes below content.
5. Content, clipped to the surface's shape.
6. Strokes above content.
7. Rim: a light sampled from what is behind the edge, in glass styles.

Where a project draws many custom surfaces, consider modeling each as data (shape, shadows, fill, material, strokes with width, alignment, blend mode and level, and patches per state) rendered by one view type. Rex keeps that data in JSON per style, so light, dark, inactive and compact are data, not code paths. In a project with few custom surfaces, apply the plane order directly.

Two measured examples:

| Plane   | Selected tab, light                                                  | Focused pane, dark glass                                             |
| ------- | -------------------------------------------------------------------- | -------------------------------------------------------------------- |
| Shadow  | blur 3.5, y 1.5, opacity 0.15, the theme's text color at 65%, masked | blur 4, y 4, opacity 0.3, black, masked                              |
| Fill    | raised surface `#FAFBFC`                                             | `#0D1117` at 80%, so the window's glass shows through                |
| Strokes | outer 0.5 pt, text at 10%; inner 0.7 pt, white at 5%, `plusLighter`  | outer 1 pt, black at 5%, `plusDarker`                                |
| Corners | 15, continuous, inside a strip of 17                                 | 10, continuous; the outer stroke follows at 11                       |
| Rim     | none                                                                 | four 34 pt edge strips sampling the backdrop, blurred and brightened |

## Corners

- Make nested corners concentric: inner radius = outer radius − inset. Rex: tab strip 17 with a selected tab of 15 at a 2 pt inset; palette 16 with rows of 12 at 4 pt; activity panel 16 with rows of 11 at 5 pt.
- A stroke of width w outside a shape of radius r uses radius r + w/2 on a frame outset by w/2.
- Use the continuous corner curve (`cornerCurve = .continuous`, `RoundedRectangle(cornerRadius:style: .continuous)`). Rex uses it at 46 call sites against 14 circular.
- Capsules, buttons and pills use a radius of half their height.
- Derive inner radii from the window's actual corner radius at runtime rather than a constant. Rex reads it on macOS 27, where the window radius is 16.
- Other Rex radii: pane cards 10, settings and onboarding group cards 12, picture tiles 14, tooltip bubble 8, keycaps 6 (large) and 4.5 (in tooltips), text fields 5.

## Hairlines

- Use 0.5 to 1 pt at 5 to 15 percent of the text color, not a flat gray.
- Inset or outset the path by half the line width so the line lands on whole device pixels, and set `contentsScale` to the backing scale.
- Pair edges: a darker line outside composited with `plusDarker`, a lighter line inside with `plusLighter`, so each darkens or lightens whatever is behind it.
- Separators in grouped rows are 1 pt at half the stroke color, inset to align with the row's text rather than the card edge.

## Shadows

- Give every shadow a `shadowPath`, and mask it out of its own shape so a translucent surface never shows its shadow through itself.
- Pair a contact shadow (blur 3, y 2, 4%) with an ambient one (blur 10, y 4, 6.4%) for floating cards. Rex's tooltips stack three: blur 10 y 4 6.4%, blur 3.5 y 1.5 7.5%, blur 3 y 2 4%.
- Tint the contact shadow with the theme's text color where it should read as part of the theme.
- In light appearance use wider, fainter shadows; in dark, tighter and denser ones, because a soft shadow vanishes on a dark ground (Rex's glass pane: blur 12, 10% in light; blur 4, 30% in dark).
- Let the window server draw shadows for windows, panels and popovers (`hasShadow`), so they dim correctly when inactive.
- Rex never uses SwiftUI's `.shadow` modifier for chrome; it draws shadows on layers so the mask and path stay under its control.

## Color and state

- Use semantic system colors for chrome text and separators (AppKit `labelColor`, `secondaryLabelColor`, `separatorColor`, `controlAccentColor`; UIKit `label`, `secondaryLabel`, `separator`, `tintColor`; SwiftUI `.primary`, `.secondary`, `.tint`), so Increase Contrast and the user's accent still apply.
- Express state as opacity of the foreground: hover 5% black in light and 7% white in dark; dividers 13.5% and 18%; text at 85, 62, 50 and 42 percent for primary, secondary, tertiary and timestamps; disabled icons 32%. Rex's ladder: 5, 7.5, 10, 13.5, 18, 30, 42, 50, 62, 85 percent. Check text rungs against contrast (see _Accessibility_): on a light surface, 50 and 42 percent fall below 4.5:1, so raise them for small text that carries information.
- Use one accent, sparingly: primary buttons, focus and selection rings, switches, the selected row. Rex's is a Display P3 blue.
- Tint destructive actions with the red at 15% behind red text, rather than a solid red button, outside alerts.

## Focus, activity and window state

| State                   | What Rex changes                                                                                                                                        |
| ----------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Region loses focus      | content, fill, stroke, rim and shadow all to 70% of their focused values                                                                                |
| Window becomes inactive | live backdrop blur replaced by a flat fill; tab strip and selection at 50%; accent buttons turn gray as stock controls do; the text cursor turns hollow |
| Hover                   | a fill at the hover opacity fades in over 0.14 s, starting from the current presentation value so a quick in-and-out never jumps                        |

Author the inactive look per surface. Never produce it with a global grayscale or saturation filter.

## Materials and glass

- Put glass (`NSGlassEffectView`, SwiftUI `glassEffect`) on containers: panels, selections, panes, palettes. Rex puts it on no button.
- Use the system's blur material and adjust it rather than building a blur yourself, so the system's own behavior (inactive windows, Reduce Transparency) keeps working.
- Ship a real fallback for older system versions instead of imitating a newer material badly. Rex has a separate style for macOS 15.
- Under Reduce Transparency, replace materials with opaque fills.

## Controls

- Switches: SwiftUI `Toggle` with the switch style, at mini size in dense settings rows.
- Segmented controls: `NSSegmentedControl` (or `Picker` with the segmented style) at large size, with SF Symbols where the choices are visual.
- Menus and value pickers: stock `Picker` with the menu style; alerts: stock `NSAlert` or `.alert`, with Cancel beside a destructive button.
- Buttons: when the stock bordered styles do not fit, one custom style with a hierarchy (primary, secondary, tertiary, link, danger) and fixed heights per control size. Rex: heights 16, 20, 24, 30, 36 pt with horizontal padding 6, 8, 10, 14, 16; capsule radius half the height; pressed mixes the color 15 percent toward black or white; primary is the accent with white text; secondary is the text color at 7.5%.
- Toolbar icon buttons: borderless, 34 pt square, SF Symbols at 13 pt medium, an 8% hover fill, a tooltip with the shortcut in a keycap.
- Text fields: a fill at radius 5 and a separate 1 pt border 0.5 pt outside it at radius 5.5; realistic placeholders; validation shown inline inside the form, which grows to fit.
- Choices that are pictures: tiles with a 1 pt border at 10%; the selected tile gets an accent ring outside it, one view moved between tiles with `matchedGeometryEffect` so the selection glides.
- Grouped forms: SwiftUI `Form` with the grouped style; cards at radius 12 and 3% fill in light; row content 10 pt inside the card; section headers at the content inset; footnotes at 50% with an `info.circle`.

## Type

- The system font throughout. Rex's chrome uses 13 pt for titles, 11.5 for subtitles, 11 for timestamps and tooltips, 12 for empty states; half-point sizes are deliberate.
- `.monospacedDigit()` on numbers that change in place.
- Balance multi-line callouts so no line ends with one word.

## Motion

- Default to `spring(response: 0.3, dampingFraction: 0.8)` and durations of 0.1 to 0.3 s. Keep visible bounce for one deliberate style.
- Animate from the presentation value so interrupted animations never jump.
- Read `accessibilityReduceMotion` (SwiftUI) or `NSWorkspace.shared.accessibilityDisplayShouldReduceMotion` and turn animation off. Offering an animation style setting is a feature.
- Pause animation in hidden windows and offscreen views.

## System surfaces the human will judge

These are look and feel when the proposal already includes the surface, and capabilities to suggest when it does not.

- Menus in Apple's order and wording, with an ellipsis on commands that ask for more input, and items disabled when they would do nothing. Give standard commands their standard shortcuts. Define each command once, with its title and shortcut, and build menus, tooltips and any command palette from that definition so every surface shows the same keys, and a rebinding changes them all. Show a shortcut in a tooltip as keycap glyphs beside the label ("Command Palette ⇧⌘P").
- Settings laid out like System Settings: a sidebar, grouped forms, and a status row for the account or service at the top.
- Settings search is a capability: what it finds and where a result takes the user are what the feature does. When the project's requirements describe it, build what they describe with these defaults for how it looks and reads: each result shows its breadcrumb ("Terminal › Cursor") and a one-line description, the chosen row is highlighted when the user arrives, and an empty search says "No Results for “…”" in Apple's wording. Synonym matching ("too loud" finds Sound volume), filtering the sidebar to matching panes, jumping to the row and ranking exact title matches first (Rex's fuzzy matching buried them) are capabilities to suggest when the requirements do not include them.
- Permission prompts that name the process macOS holds responsible, and say why the permission is needed. Walking the user through System Settings (opening the exact pane, staying beside it, showing the gesture, updating as permission is granted) is a capability: build it when the proposal describes it, and otherwise suggest it.
- Dock badge and Dock menu, menu bar extra, notifications. Rex lets the user switch each channel off per state; that is a capability to suggest.
- Support actions (copy version, copy debug info, diagnostics) in a menu, and an About window that shows one version everywhere.
- A DMG with @1x and @2x background art and no Finder chrome; a Homebrew cask with complete `uninstall` and `zap` paths; signed updates that wait for a quiet moment.

## Accessibility

- Give every custom control its role, label and state (`accessibilityAddTraits(.isSelected)`, `setAccessibilitySelected`), and label icon-only buttons ("Close").
- Describe visual-only previews in words ("Typography preview: regular, bold, and italic terminal text.").
- Speak chords in full in accessibility values ("Shift Command N").
- Meet Apple's minimum contrast of 4.5:1 for text up to 17 pt and 3:1 for larger or bold text, in every theme and appearance, including text drawn at an opacity of the foreground. Check each text opacity against the surface it sits on.

## Checking your build

- Exercise each state in a debug build: switch appearance, activate another app for the inactive window, empty the data, force errors, deny permissions.
- Inspect geometry with Xcode's view debugger, or print layers in `lldb` (`cornerRadius`, `cornerCurve`, `borderWidth`, `shadowRadius`, `shadowOffset`, `shadowOpacity`, `compositingFilter`, `mask`) to confirm radii, strokes, shadows and opacities match what you intended.
- Use Accessibility Inspector on every custom control, and Xcode's environment overrides (or System Settings › Accessibility › Display) for Reduce Motion, Reduce Transparency, Increase Contrast and larger text.
- Capture windows at 2x (`screencapture -l <window id>`) and compare light, dark, active and inactive side by side.

## Where Rex's polish ran thin

Calibration for the checklist: a stock diagnostics window with log text clipped at its left edge; settings search so fuzzy that "colour" returned 150 results with the wrong one first; a tooltip left at its old position after the toolbar moved; "beta" wording on the website after launch. Polish concentrates where people look first and longest, so check the surfaces they look at last.
