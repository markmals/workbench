---
title: A Vision for Workbench
updated: 2026-12-20
---

# A Vision for Workbench

## Introduction

Workbench is the structure that keeps agentic development honest.

An agent that goes straight from a request to an implementation produces code nobody specified, tests that agree with whatever got written, and documentation reverse-engineered from the result. Everything corroborates everything else, and none of it is evidence.

Workbench breaks that loop by insisting the same intent be written down more than once, in forms that can disagree: a proposal that records what was meant and why, a current specification that states what the project now requires, tests that encode it executably, guides that explain it in prose, code that implements it, and a preview that lets a human exercise it. Disagreement between those representations is the signal. The process exists to surface it before release rather than after.

It is for someone who works with a coding agent daily, on projects they will still be maintaining in a year, and who has noticed that the failure mode is not bad code — it is code nobody decided on. Workbench assumes a single human owner reviewing an agent's work, not a large team with an existing request-for-comments process, and it assumes that human intends to remain the authority over product intent while delegating implementation.

## Goals

**Make intent explicit before implementation begins.** The proposal exists so that what was meant is recoverable independently of the conversation that produced it. Intent is what a feature does; its look and feel is decided by the human on the running software, where a preview shows it better than prose can.

**Keep several independent representations of that intent.** Current specifications, tests, guides, code, and preview each describe the same behavior differently, so that a defect in one is visible against the others.

**Make disagreement between them visible before release.** The implementing agent's self-check and an independent adversarial review exist to find contradictions, not to confirm that work looks finished.

**Keep current requirements findable.** Each requirement has one current owner, in whatever form suits its surface, and a change edits that owner directly. Nobody should have to replay a chain of proposals to learn what applies now.

**Preserve the reasoning, not just the result.** Proposals, the rationale in decisions and policies, and review discussion outlive the change, and Git keeps every earlier version of the current files. A future reader needs to know why, and the diff will not tell them.

**Keep the human as the final authority.** Agents implement, review, and refute. They do not ratify their own work.

## Minimum viable product

A versioned package a project pins and sets up with one command, which gives it, on day one:

- the artifact structure — vision, current specifications in whatever form suits each surface, policies, decisions, proposals, guides — with templates that make the right shape the easy shape, and optional guidance for specifying behavior in Gherkin;
- skills covering each phase of the process, written so any competent coding agent can execute them;
- a command-line tool that mechanically enforces the parts of the process a machine can check, wired into continuous integration;
- a documentation site that publishes the vision, the process, the record, and the guides;
- a preview mechanism appropriate to what the project is.

It must be adoptable by an agent in a single session, a collaborator joining a project must be able to ready their machine with one command or by asking their agent, it must reach every project as an update to that pin rather than as a copy to merge by hand, and it must not assume a language, a framework, a platform, or a particular coding harness.

## Design principles

**No single artifact defines a feature.** Every representation is a check on the others. Removing one does not simplify the process; it removes a check.

**Enforce mechanically or not at all.** A rule that lives only in prose is a rule that will be missed. Anything expressible as a validator rule, a continuous-integration step, or a template section belongs there instead.

**Ceremony must earn its cost.** Every step exists because skipping it produced a specific, recurring failure. A step that cannot be justified that way gets deleted.

**Templates teach.** A template that only names its sections produces documents that only fill them in. Each one carries enough instruction that a good document can be written from it alone.

**Previews expose behavior, not descriptions of behavior.** Review of prose is not review of behavior, so every change is exercised through the cheapest realistic artifact that runs.

## Beyond the minimum

Directions worth considering once the core is proven:

- richer mechanical checks — current specifications with no corresponding tests, guides describing behavior no test covers, policies nothing has cited in a long time;
- a dependent-project workflow, where a preview published by one repository is consumed by draft pull requests in others and moved onto the production release automatically;
- worked examples of the process running end to end on projects of different shapes, since the hardest thing to convey about a process is what good output looks like;
- repeated measurement of which stages earn their cost as models change; [proposal.0003](proposals/0003-fit-the-harness-to-current-models.md) ran the first such experiment, and whether adversarial review catches what the self-check misses remains open.

## Non-goals

**Not a project scaffold.** Workbench does not choose your language, framework, or architecture. Version 1 did, and the process became the small part of a large repository about stacks.

**Not tied to one coding harness.** The process ships as harness-neutral Markdown in the package, and each harness loads it through a small committed declaration or, where the harness will not follow the package link out of the repository, a gitignored copy that `mise install` refreshes, because shipping configuration for harnesses nobody here verifies is worse than one shared format.

**Not an issue tracker.** Beads holds the work graph, including defects that outlive a pull request. Tools that track work better than a directory of markdown files already exist, and competing with them would cost more than it returns.

**Not a substitute for judgement.** Every gate here can be satisfied superficially by an agent determined to look done. The process makes that harder and more visible; it does not make it impossible, and treating it as though it does would be the most expensive mistake available.

## Revision history

- **2026-12-20** — Made Antigravity a third harness that loads Workbench, from a gitignored copy of the package that every `mise install` refreshes because Antigravity refuses plugin paths outside the repository, after human acceptance of [proposal.0010](proposals/0010-load-workbench-in-antigravity.md).
- **2026-12-04** — Taught the polish skill how to make the agent's first look-and-feel choices and check them before the human sees them, with platform references that load only on their platform, starting with Apple, after human acceptance of [proposal.0009](proposals/0009-teach-interface-craft.md).
- **2026-12-03** — Made joining an existing project as easy as adopting one: a committed bootstrap script and a machine check ready a collaborator's machine and their coding agent's shells, after human acceptance of [proposal.0008](proposals/0008-collaborator-onboarding.md).
- **2026-11-16** — Made Workbench a versioned package that projects pin and update, with a command-line tool and plugin content in place of copied files, after human acceptance of [proposal.0007](proposals/0007-depend-on-workbench.md).
- **2026-11-15** — Took every check out of the agent's loop and its git hooks, leaving the gate to continuous integration, and synced the Beads work graph across machines through each project's own repository, after human acceptance of [proposal.0006](proposals/0006-drop-harness-hooks-and-sync-beads.md).
- **2026-11-15** — Made current specifications the owners of current requirements, kept proposals as the record of each change, and treated policies and decisions as current files revised in place, after human acceptance of [proposal.0005](proposals/0005-current-specifications.md).
- **2026-11-03** — Limited intent to what a feature does and left look and feel to the human on the running software, after [proposal.0004](proposals/0004-make-room-for-ui-polish.md) gave interface polish a place outside proposals.
- **2026-10-30** — Replaced the separate cross-artifact review with the implementer's self-check and recorded the first stage-cost measurement, after [proposal.0003](proposals/0003-fit-the-harness-to-current-models.md) collapsed the implementation phase's review ceremony.
- **2026-08-26** — Recorded the guides as part of the minimum viable product, after [proposal.0001](proposals/0001-workbench-2.md) brought them into scope and delivered them.
- **2026-08-25** — Initial vision, written alongside [proposal.0001](proposals/0001-workbench-2.md).
