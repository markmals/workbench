---
id: proposal.0009
title: Teach the Craft of a Finished Interface
authors: [markmals, claude-opus-5-5]
status: draft
pull-request: https://github.com/markmals/workbench/pull/18
issues: []
supersedes: []
---

# Teach the Craft of a Finished Interface

## Summary

`polishing-a-ui` teaches the polish loop but not what good look and feel is. Extend it to guide the agent's first choices: design every state, follow platform conventions, keep visual values restrained, check before showing. Add an Apple construction reference. Web follows after a separate research session.

## Motivation

[Proposal 0004](0004-make-room-for-ui-polish.md) settled who decides look and feel: the human, on the running UI. It also left the agent a job. During implementation, "the agent chooses the look and feel a proposal leaves open to fit the project's existing interface and its platform's conventions" ([`PROCESS.md`](../PROCESS.md#feature-development)). Nothing tells the agent how to make those choices well, so it makes them from generic defaults.

The polish loop is only as fast as its first draft is good. When every draft starts from generic defaults, the human spends polish rounds asking for things a careful engineer would have done unprompted. Some of those things are never asked for, because nobody looks at that state during review: a window that looks the same active and inactive, a control with no disabled appearance, an error that says what failed but not what to do, a hairline at whatever width the API defaulted to, a shadow that shows through its own translucent surface, a custom control that VoiceOver cannot read.

This is not a feature anyone would propose. "Make the app polished" describes no capability, and a proposal must not record look and feel. The work belongs inside the work that already happens: implementation, where the agent makes first choices, and polish, where it makes the changes the human directs and suggests others. Both already run through `polishing-a-ui` or name it. The skill holds the loop and its boundaries, and nothing about the craft.

## Domain grounding

### Established context

Mark named Rex 1.0.0 (Superlogical's terminal multiplexer for macOS and iOS, build 2275, generally available 3 December 2026) as the most polished app they use. It was studied in a disposable macOS 27 virtual machine through its accessibility and view trees, about 120 screenshots, and 30 Core Animation layer dumps of its running windows, and through its public website, documentation, changelog and press coverage. The evidence stays on Mark's Mac and is not published.

What generalizes, as observed in the running app:

- Every state is designed. Chrome has values for light and dark, active and inactive window, focused and unfocused regions, two densities and two material styles. An inactive window drops its live backdrop blur and dims its tab strip to 50 percent; an unfocused pane dims everything it draws to 70 percent.
- Platform conventions come first. Switches, steppers, segmented controls, menus and alerts are stock, at the size that fits their context. Custom styling is limited to one capsule button style with fixed heights per control size, toolbar icon buttons, text fields and keycaps. Glass is applied to containers, never to buttons.
- Visual values are few and relative. Nested corners are concentric (an outer radius of 17 with a selection of 15 at a 2-point inset). Hairlines are 0.5 to 1 point at 5 to 15 percent of the text color, offset by half their width so they land on pixels. Shadows are small and paired (a tight contact shadow and a soft ambient one) and are masked so they never show through their own translucent surface. Hover, divider and secondary-text colors are opacities of the foreground color, so every theme inherits them.
- Choices apply live, and previews reflect the user's other current choices.
- Where the system is awkward, the app guides the user through it. Granting Full Disk Access opens the right System Settings pane, docks a helper beside it with a looping demonstration of the drag, and updates as permission is granted.
- Copy names the real actor in privacy prompts, states the consequence in confirmations and gives the next step in errors.
- One registry of about 246 actions feeds the command palette, menus with live shortcuts, Shortcuts and AppleScript, a command-line tool and scripting. Settings are searchable by synonyms and reachable directly.
- Robustness reads as polish. Quitting asks nothing because relaunch restores every window, tab and pane.
- Custom controls report their state to accessibility, visual previews have spoken descriptions, Reduce Motion turns animation off, and every theme keeps secondary text near 5:1 contrast.
- Polish is uneven where attention was not paid: a stock diagnostics window with clipped text, noisy search ranking, website copy still saying "beta" after launch. Craft is a habit applied surface by surface, not a property of a brand.

Apple's guidance agrees where it speaks: [Materials](https://developer.apple.com/design/human-interface-guidelines/materials), [Motion](https://developer.apple.com/design/human-interface-guidelines/motion), [Writing](https://developer.apple.com/design/human-interface-guidelines/writing), [Privacy](https://developer.apple.com/design/human-interface-guidelines/privacy), [Accessibility](https://developer.apple.com/design/human-interface-guidelines/accessibility), [`NSGlassEffectView`](https://developer.apple.com/documentation/appkit/nsglasseffectview), and concentricity in [Get to know the new design system](https://developer.apple.com/videos/play/wwdc2025/356/) (WWDC25).

There is no equivalent reference for the web. Mark cannot name a web app with Rex's level of polish; ChatGPT is the closest candidate they have used.

### Relevant constraints and principles

- [Proposal 0004](0004-make-room-for-ui-polish.md) is binding. Proposals specify what a feature does; look and feel is decided by the human on the running UI and never recorded in a proposal; outside an approved proposal, the agent suggests look-and-feel changes and makes only the ones the human directs; recurring conventions may become policies after discussion. It kept "design systems, and design tokens" out of Workbench as project and stack choices.
- The vision says Workbench "must not assume a language, a framework, a platform, or a particular coding harness", and that it is "not a project scaffold". Platform knowledge that loads only on that platform assumes nothing, but it is new for Workbench.
- The vision's "enforce mechanically or not at all" cannot apply to taste. As in proposal 0004, the line lives in a skill, and the check is the human looking at the running UI.
- Some of what makes Rex feel finished is what the feature does, not look and feel: a guided permission flow, searchable settings, an action registry, lossless relaunch. Under proposal 0004 the agent may not build these under the name of polish.

### Quality bar

Given the same proposal-sized interface task, an agent with the revised skill produces a first build in which the human finds fewer things to ask for than one built with the current skill: states designed beyond the happy path, stock controls where they fit, consistent and restrained visual values, accessible custom controls, and copy that gives the next step. It suggests, and does not build, capabilities the task does not describe. The comparison is judged by Mark on screenshots and running builds, not by reading the skill.

### Remaining uncertainty

- Rex's iOS app was not inspected at runtime, so iOS guidance rests on Apple's documentation and the macOS evidence.
- Animation timing could not be recorded in the virtual machine.
- Whether one study generalizes to apps unlike a terminal multiplexer. The habits are stated without terminal-specific detail, and the preview uses a different kind of app.

## Existing baseline

Workbench at `47c6e3d`:

- [`polishing-a-ui`](../plugin/skills/polishing-a-ui/SKILL.md) (63 lines) holds the line between look and feel and what a feature does, the polish loop, keeping other representations true, landing, and red flags. It says nothing about what makes a choice good. Preserve all of it.
- [`PROCESS.md`](../PROCESS.md#feature-development), the [process contract](../plugin/rules/workbench.md) ("Stay inside the proposal"), [`implementing-a-proposal`](../plugin/skills/implementing-a-proposal/SKILL.md) and [Running a Feature](../guides/running-a-feature.md) step 4 each say the agent chooses open look and feel to fit the project and platform. Only `implementing-a-proposal` names `polishing-a-ui`, and only for the human's refinement.
- Proposal 0004's Future directions anticipated "a shared starting policy for common look-and-feel conventions, such as following the platform's interface guidelines".
- Outside Workbench, Mark's global `impeccable` skill is a broad web design skill. It shows that design vocabulary helps agents, but it is web-only, not part of Workbench, and not grounded in a measured native app. A template-owned skill was drafted for Mark's Apple templates as [agentic-projects proposal 0011](https://github.com/markmals/agentic-projects/pull/5) and withdrawn in favor of this change, because two skills about the same interface work would overlap.

## Proposed solution

Make `polishing-a-ui` the one skill for interface look and feel, from the agent's first choices to the human's last adjustment. It keeps everything it holds now. It gains a short, platform-neutral account of the craft, a check the agent runs before showing anything, a rule for capabilities the craft suggests, and platform references loaded on demand. The first reference is Apple. Web gets its reference after a separate research session finds a reference worth studying.

```text
Proposal: "The user chooses a folder for the library and is told when access is missing"
  current skill → one settings row and one error string, happy path only
  revised skill → the same behavior, plus inactive, empty, disabled and denied states designed;
                  stock controls at the right size; copy that gives the next step;
                  a one-line suggestion that a guided permission flow could be its own proposal
```

Approaches, for the human to choose:

- A, recommended: everything in Workbench. The skill and its platform references ship in the package, so every project gets them through its pin.
- B: core in Workbench, platform references owned by project templates. The skill loads a project's platform reference when one exists. Workbench stays free of platform detail, but the craft lives in two places and versions twice.

[NEEDS CLARIFICATION: Approach A or B? A gives one home and one version; B keeps platform detail out of Workbench, as its vision prefers for stacks.]

## Detailed design

### `polishing-a-ui`

[`plugin/skills/polishing-a-ui/SKILL.md`](../plugin/skills/polishing-a-ui/SKILL.md) keeps its name, its line between look and feel and what a feature does, its loop, its rules for keeping other representations true, its landing table and its stop rule. It changes as follows, and stays under about 140 lines.

- Description: triggers also when choosing look and feel a proposal leaves open during implementation, and before showing an interface to the human. The description contains no `: `, as `tests/package.rs` requires.
- Opening: the skill covers the agent's first choices as well as the loop. The agent's choices are provisional until the human has seen them on the running UI.
- New section, "Choosing look and feel". Platform-neutral habits, each with its reason: follow the platform's conventions and stock controls before customizing; design every state of each surface you touch (appearance, window and focus activity, hover, pressed, disabled, empty, loading, error, denied, first run); keep visual values few and relative (concentric radii, hairlines aligned to pixels, small paired shadows that do not show through their surface, state colors as opacities of the foreground); keep motion short, purposeful, and off under the reduced-motion setting; build accessibility into custom work; make wording name the actor, state consequences and give the next step, conveying what the proposal says the message must convey.
- New section, "Before you show it". A short checklist the agent walks on the running UI before each handoff: every state above, both appearances, the platform's accessibility settings, contrast, and the screen reader on custom controls.
- New section, "When craft points to a capability". Guided system flows, searchable settings, a shared action model, restored sessions and status surfaced across the system are what a feature does. Inside a proposal, the agent mentions the idea in one line and builds nothing the proposal does not describe. Between proposals, it suggests the idea, and the human decides whether it gets the proposal question or a Beads item.
- New section, "Platform references". Which reference to read for which platform; on a platform without one, the habits above still apply.
- Red flags gains rows: showing only the happy-path state; building a custom control where a stock one fits; building a capability the proposal does not describe because polish suggested it; presenting a measured value from a reference as a decision rather than a default.

### New: `plugin/skills/polishing-a-ui/references/apple.md`

Construction on Apple platforms, read when the project builds with AppKit, UIKit or SwiftUI:

- Surfaces as separate layer planes: shadow, fill, material, strokes, clipped content, rim. Masking a shadow out of its own surface. Concentric radii derived from the container, and from the window's corner radii where the system reports them. Hairlines offset by half their width and composited with `plusDarker` or `plusLighter`. Opacity ladders for state colors. One dimming factor for unfocused regions. Inactive-window behavior. Glass on containers only.
- Controls: which stock controls to use at which control size, and when one custom button style with fixed heights per size is justified.
- Integration surfaces the human will judge: menus and shortcuts, Settings layout and search, system permission prompts, Dock and menu bar status, notifications, the installer and the About window.
- Accessibility settings in custom drawing: Reduce Motion, Reduce Transparency, Increase Contrast.
- Checking a build: the view debugger and a debug build's layer tree for radii, strokes, shadows and opacities; Accessibility Inspector; appearance and accessibility overrides.
- Rex as a case study: measured values with the reason for each, offered as defaults to show the human. Values come only from observing the running app (its rendered output, view tree and layer state), never from its code, binaries or bundled files, and no screenshots, assets or strings are included.

### Naming the skill where look and feel is chosen

Each of these already says the agent chooses open look and feel to fit the project and platform. Each adds that it does so with `polishing-a-ui`:

- [`PROCESS.md`](../PROCESS.md#feature-development), the paragraph on polish.
- [`plugin/rules/workbench.md`](../plugin/rules/workbench.md), "Stay inside the proposal", and the same sentence in [`plugin/output-styles/workbench.md`](../plugin/output-styles/workbench.md), whose body must match.
- [`implementing-a-proposal`](../plugin/skills/implementing-a-proposal/SKILL.md), the paragraph on production code, which now names the skill for the agent's choices as well as the human's refinement.
- [Running a Feature](../guides/running-a-feature.md), step 4 of implementation, for the human reader.

### Supporting changes

- A change file in `.changeset/` describes the change for adopters.
- `mise run check` passes.

## Compatibility

No artifact, frontmatter field, validator rule, status, phase or command changes. Existing proposals and projects are unaffected until they update their Workbench pin, after which agents read the longer skill. No rule in the current skill is removed or weakened.

## Implications on adoption

Projects get the change by updating their Workbench pin. Nothing to migrate. A project without a user interface never triggers the skill. Reverting is pinning the previous release.

## Scope

- Revise `polishing-a-ui` and add `references/apple.md` as described.
- Name the skill in `PROCESS.md`, the process contract and its output style, `implementing-a-proposal`, and Running a Feature.
- Add a change file.
- Produce the preview below.

### Out of scope

- A web reference. There is no agreed reference web app to study yet. A separate research session follows this proposal: Mark chooses one or more candidates (ChatGPT, and others proposed at that time), they are studied as Rex was, through their running interfaces, computed styles, states, flows and copy, and the result is proposed as `references/web.md`. Until then, web projects get the platform-neutral habits only.
- Design tokens, design systems or starting policies. They remain project choices, as proposal 0004 decided.
- Building any capability the craft points to. Each one is a feature for a project's own proposal.
- Publishing the Rex evidence, or anything taken from Rex's code, binaries or bundled files.
- Changes to the line between look and feel and what a feature does.

## Preview

- Artifact: before-and-after screenshots and a command to run each build locally. Two throwaway apps are made from the `apple-utility` template in Mark's agentic-projects, one with `.workbench` linked to Workbench `main` and one linked to this branch's `plugin/`. A fresh agent in each implements the same short, proposal-sized interface task from the same brief, with no other guidance. Screenshots show both builds in light and dark, active and inactive, and in their empty, error and denied states. Each build runs with `mise run dev` from its checkout, whose path the pull request gives.
- Reason: the change alters what an agent builds, and the human judges look and feel by seeing it. The same task under both skills isolates the skill's effect.
- Cleanup: delete both throwaway apps after acceptance, with explicit confirmation.

## Policies and decisions checked

- `policies/` and `decisions/` contain only their READMEs.
- [Proposal 0004](0004-make-room-for-ui-polish.md): this change keeps its line, its loop, its landing rules and its exclusion of design tokens. It adds knowledge to the skill 0004 created and does not move look and feel into proposals.
- [`VISION.md`](../VISION.md): addressed under _Relevant constraints and principles_. Approach A is the one that tests "must not assume a platform"; references load only on their platform.

## Future directions

- The web research session and `references/web.md`, described under _Out of scope_.
- References for other platforms (Android, terminal interfaces) when a project needs them and a reference worth studying exists.
- A starting policy for look-and-feel conventions, as proposal 0004 anticipated, if polish sessions keep applying the same rules across projects.

## Alternatives considered

- A separate craft skill beside `polishing-a-ui`. Two skills about the same interface work would trigger together, overlap and drift. Mark chose to combine them.
- A template-owned skill in Mark's Apple templates ([agentic-projects proposal 0011](https://github.com/markmals/agentic-projects/pull/5)). It reaches only projects made from those templates, and it duplicates `polishing-a-ui`'s territory. Withdrawn.
- Rely on the global `impeccable` skill. It is web-only, not part of Workbench, and not grounded in a measured native app.
- Encode the values as design tokens. Tokens fix one product's look; they do not teach an agent to design states, wording or accessibility, and proposal 0004 left tokens to projects.
- Wait for the web reference and ship both together. The Apple evidence is ready, and the platform-neutral habits help web projects now.

## Open questions

- The choice between approaches A and B, under _Proposed solution_.
- [NEEDS CLARIFICATION: Workbench is public. Should the Apple reference name Rex and give its measured values, or state the same defaults without naming their source?]

## Acknowledgments

Rex by Superlogical is the reference throughout. Its makers did not take part in this work.
