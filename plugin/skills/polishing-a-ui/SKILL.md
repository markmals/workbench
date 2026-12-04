---
name: polishing-a-ui
description: Use when choosing or refining how an interface looks or is operated (layout, spacing, sizes, type, color, motion, controls, states, wording), whether choosing look and feel a proposal leaves open during implementation, checking an interface before showing it to the human, during human review, or between proposals, or when asked to make a screen look, feel, or seem finished.
---

# Polishing a UI

Look and feel — how an interface looks and how it is operated — is decided by the human on the running UI, not in a proposal. Polish is that loop: the human looks, asks, and looks again. Keep the loop fast, and notice when a request stops being polish.

The loop is only as fast as its first draft is good. When you choose look and feel a proposal leaves open, choose as a careful engineer would and check it on the running UI before the human sees it. Your choices are a draft; the human decides.

## What counts

| Look and feel: polish                                                   | What the feature does: proposal path                                       |
| ----------------------------------------------------------------------- | -------------------------------------------------------------------------- |
| Layout, sizes, spacing, type, color, icons, motion                      | What a user can do or find out                                             |
| Which control presents a choice; what activating an element opens       | States and outcomes the user observes                                      |
| Wording of labels and messages                                          | What a message must tell the user; words that are themselves a requirement |
| How a screen meets an accessibility commitment                          | The commitment itself                                                      |
| A command-line tool's colors, alignment, progress display, help wording | Its commands, flags, exit codes, machine-readable output                   |

The test: would the sentence change if the screen were redesigned while the feature did the same thing? A change that removes something a user could do or find out is never polish. When a request could be either, ask the human which it is in one line before acting.

A look-and-feel detail an earlier proposal happens to pin, such as a window width or a button's color, is still polish. Change it and leave the proposal alone; it is the history of what was decided then.

## Choosing look and feel

Apply these to every surface you build or touch, not only the one in the request.

- Follow the platform's conventions before inventing: its controls, menus, shortcuts, settings layout, alert and sheet patterns, terminology, and the ellipsis on commands that ask for more input. Use a stock control at the size that fits its context, and build a custom one only where the platform has none or the stock one looks wrong there. Users already know stock controls, and they inherit accessibility and new system versions for free.
- Design every state a surface can reach: light and dark; active and inactive window; focused and unfocused regions; hover, pressed, selected and disabled; empty, loading, partial, error, offline, permission denied and first run. A state you did not design is still shown, by accident. Disable a command that would do nothing right now rather than letting it fail.
- Keep visual values few and relative. Derive a nested corner radius from its container: the inner radius is the outer radius minus the inset. Draw hairlines thin, translucent and aligned to device pixels. Keep shadows small and soft, pair a tight contact shadow with a wider ambient one, and never let a shadow show through its own translucent surface. Express hover, pressed, divider, secondary-text and disabled colors as opacities of the foreground color from one short ladder, so every appearance and theme inherits them. Dim unfocused regions by one factor. Prefer the system font and the system's semantic colors.
- Keep motion short and purposeful: about 0.1 to 0.3 seconds, highly damped, and interruptible from wherever it is. Turn it off under the reduced-motion setting, and stop what is offscreen.
- Show real content in previews, placeholders and empty states: a plausible host name, a real build line, the user's own name. Apply a choice live, and let each preview reflect the user's other current choices. Update status in place ("Install" becomes "Installed") rather than adding a confirmation.
- Write each message to say who is acting, what will happen, and what to do next. Errors name what is accepted, confirmations state the consequence, and permission prompts name the real requester. What a message must convey comes from the proposal; its words are your draft. Use real typography: curly quotes, the ellipsis character, keycap glyphs.
- Build accessibility into custom work. Every custom control reports its role, state and label; a visual-only preview gets a spoken description; contrast holds at every opacity you use; custom drawing honors reduced motion, reduced transparency and increased contrast.

## Before you show it

On the running UI, before each handoff to the human:

1. Walk every state the surface can reach, in both appearances, with the window active and inactive.
2. Turn on the platform's reduced-motion, reduced-transparency and increased-contrast settings, and enlarge text where the platform supports it.
3. Operate each custom control with the keyboard alone and with the screen reader.
4. Look for clipped, truncated or stale text at every size the window allows.
5. Fix what you find, then tell the human what to look at.

## When craft points to a capability

Some of what makes an app feel finished is what it does, not how it looks: guiding the user through a system settings flow, searchable settings, one action model behind menus, shortcuts and a command palette, restoring every window on relaunch, status surfaced across the system. These are features. Inside a proposal, mention the idea in one line and build nothing the proposal does not describe. Between proposals, suggest it, and the human decides whether it gets the proposal question or a Beads item.

## Platform references

| Platform                       | Read                                       |
| ------------------------------ | ------------------------------------------ |
| Apple (AppKit, UIKit, SwiftUI) | [references/apple.md](references/apple.md) |

Other platforms have no reference yet; the habits above still apply. A reference's values are defaults to show the human, not decisions.

## The loop

1. Get the interface running where the human can see it — a development server, a simulator or installed build, or the pull-request preview — and keep it current after every change.
2. Make one change, or one small coherent set, at a time. Say what changed and where to look.
3. When the human is weighing options, show them rather than describe them.
4. The human keeps or reverts each change. Continue until they are satisfied.
5. Commit kept changes at natural points. The message names what changed and, when it is not obvious, why.

Outside an approved proposal, suggest look-and-feel changes but make only the ones the human directs.

## Keep the other representations true

- `mise run check` passes before every push.
- A test that breaks because it asserted look and feel is rewritten to assert behavior, never re-pinned to the new look. A behavior assertion is never weakened.
- Update any guide that names, shows, or places an on-screen element you changed.
- Never break an accessibility commitment or a platform requirement.
- When the human applies the same rule repeatedly, such as a spacing scale, a type ramp, or sentence-case labels, suggest recording it as a policy. Record it only after discussing it with them.

## Landing it

| Where                                              | What happens                                                                                                                                                                                                                         |
| -------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| A proposal being implemented or in `active-review` | Commits on its branch, then a refreshed preview. No proposal edit, no status change, no readiness report, no adversarial review.                                                                                                     |
| Between proposals                                  | No proposal question. Land it the way the project lands other changes made without a proposal: a branch and pull request with a change file where the project works through pull requests, otherwise commits. Say which in one line. |

## When a request changes what the feature does

Stop on that request and keep polishing the rest. In review, it goes through the proposal first, after the human returns the work with `returned-for-revisions`. Between proposals, ask the human whether they want a proposal for it.

## Red flags

| You are about to                                                                                     | Instead                                                   |
| ---------------------------------------------------------------------------------------------------- | --------------------------------------------------------- |
| Edit a proposal to record look and feel                                                              | Commit the code; the running UI is the record             |
| Change a status or post a readiness report for a polish round                                        | Push, refresh the preview, and say what changed           |
| Ask "Do you want a proposal?" for spacing, color, a control, or wording that is not a requirement    | Make the change                                           |
| Change words a proposal makes a requirement (legal text, text a user types or matches, a fixed term) | Treat it as what the feature does: take the proposal path |
| Polish without a running UI the human can see                                                        | Start one first                                           |
| Update a test's expected color, size, or label to match the new look                                 | Rewrite the test to assert behavior                       |
| Call a change to what a user can do "polish"                                                         | Stop and take the proposal path                           |
| Show the human only the happy-path state                                                             | Walk every state first, as in _Before you show it_        |
| Build a custom control where a stock one fits                                                        | Use the stock control at the size that fits               |
| Build a capability because polish suggested it                                                       | Mention it in one line; the human decides                 |
| Present a reference's value as the decision                                                          | Offer it as a default and show it running                 |
