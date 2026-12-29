---
id: guide.joining-a-project
title: Joining a Workbench Project
---

# Joining a Workbench Project

## What it does

You have been invited to a project that uses Workbench, and you can clone its repository. Before you or a coding agent can work in it, your machine needs four things: [mise](https://mise.jdx.dev), the tools the project pins, `.workbench`, and a GitHub CLI login. `.workbench` is a link to the Workbench package; it is not in the repository, because every machine makes its own. The project's `scripts/bootstrap` sets up the first three and tells you how to do the fourth. It is safe to run again whenever something seems wrong.

There are two ways to start, and they end in the same place. If you are adding Workbench to a project rather than joining one, read [Getting Started](./getting-started.md) instead.

The script finishes with `workbench project doctor`, which checks this machine; [Check this machine](./record-validation.md#check-this-machine) says what each of its checks looks for, and the [CLI reference](../plugin/reference/cli.md) states both commands' exact contracts. You need macOS or Linux, and `curl` if mise is not installed yet.

## Option 1: run one command first

This is the smoothest path. Clone the repository and run the script before you open a coding agent:

```sh
git clone <repository URL>
cd <repository>
./scripts/bootstrap
```

The script does four things, in order:

1. It installs mise into `~/.local/bin` if mise is missing.
2. It asks once whether to configure your shell: `Configure your zsh profile so terminals and coding agents can find mise? [Y/n]`. Yes adds a few lines to your shell's startup files, listed in [What the script changes](#what-the-script-changes). No leaves them alone.
3. It trusts the project's `mise.toml`, runs `mise install`, which installs the pinned tools, links `.workbench`, and copies what Antigravity loads into `.agents/plugins/workbench/`, and runs `mise run setup`, which installs the Git hooks and this machine's copy of the project's work tracker.
4. It runs `workbench project doctor` and prints each check. It exits with the doctor's status: zero when nothing failed, even with warnings, and non-zero when something still needs you.

If it configured your shell, open a new terminal window so the change takes effect, and quit and reopen your coding agent's app. Then open the repository in your coding agent. Because `.workbench` exists before the first session starts, Workbench loads straight away.

## Option 2: open your coding agent first

Open the repository in Claude Code, Oh My Pi, Antigravity, Codex, Cursor, or another agent, and ask it to help you get set up. You can also just start asking for work; the project's `AGENTS.md` tells the agent to check for `.workbench/rules/workbench.md` first. When it is missing, the agent:

1. Runs `./scripts/bootstrap`. The agent's shell has no terminal, so the script never changes your shell's startup files on its own.
2. Reads what `workbench project doctor` reported. If `agent-shell-path` failed, meaning the shells the agent runs commands in cannot find mise, it asks you before running `./scripts/bootstrap --configure-shell`. If you would rather edit the files yourself, the doctor's fix shows the lines to add. If `gh-auth` warned, it walks you through `gh auth login`.
3. Reads `.workbench/rules/workbench.md` and carries on in the same conversation.
4. Tells you how to load Workbench into the harness.

Claude Code and Oh My Pi load their plugins when a session starts, and this session started before `.workbench` existed, so Workbench's skills are not in their menus yet. Type `/reload-plugins` to load them without losing the conversation. If Oh My Pi still does not show them, `/restart` relaunches it and resumes the same conversation. In Antigravity and other harnesses, start a new session when convenient; until then the agent reads Workbench's files directly.

## Log in to GitHub

Workbench runs on pull requests, so the GitHub CLI needs your credentials:

```sh
gh auth login
```

Until you do, the doctor warns about `gh-auth`, and `mise run status` reports the pull request as unknown rather than guessing.

## Trust the folder in Claude Code

The first time you open the repository in Claude Code, it asks whether you trust the folder. Workbench loads only after you accept. Each Git worktree is a separate folder, so Claude Code asks again in a new one.

## Check again later

Run the same check whenever something seems wrong, after a pin change, or on a new machine:

```sh
mise run doctor
```

A machine that is ready except for the GitHub login prints something like this. Under each check that is not `ok` it shows what it found and the fix:

```text
ok    mise-installed    mise is installed
ok    agent-shell-path  Non-interactive zsh finds mise and its shims
ok    mise-trusted      mise.toml is trusted
ok    package-link      .workbench links Workbench 3.1.0, the pinned release
ok    git-hooks         hk runs the commit-msg hook
ok    beads             This machine's Beads replica is initialized
warn  gh-auth           gh is not logged in
        You are not logged into any GitHub hosts. To log in, run: gh auth login
        fix: Run `gh auth login`
ok    harnesses         Claude Code, Oh My Pi, and Antigravity load Workbench

Next steps:
  1. Run `gh auth login`

Ready: 7 ok, 1 warn, 0 fail
```

`mise run status` then tells you where the project's work stands and what happens next.

## What the script changes

The script edits only your shell's startup files, and only with your yes or `--configure-shell`. Every block it adds starts with the comment `# added by workbench bootstrap`, so you can find and delete it. It leaves a file alone when your shell already finds mise and its shims the way a coding agent starts it, or when the file already activates mise, and running it again never adds a second copy. With `--no-shell-config` it never edits them, and it refuses `--configure-shell` and `--no-shell-config` together.

| Shell | File                                                                  | What it adds                                                                                                                                                      |
| ----- | --------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| zsh   | `~/.zshenv`                                                           | The directory holding mise (usually `~/.local/bin`) and mise's shims on `PATH` for every zsh, including the non-interactive ones a coding agent runs commands in. |
| zsh   | `~/.zprofile`                                                         | `mise activate zsh --shims`, for login shells and the apps that start one.                                                                                        |
| zsh   | `~/.zshrc`                                                            | `mise activate zsh`, for terminals.                                                                                                                               |
| bash  | `~/.bash_profile`, or `~/.profile` when there is no `~/.bash_profile` | mise's directory and its shims on `PATH`, and `mise activate bash --shims`, for login shells.                                                                     |
| bash  | `~/.bashrc`                                                           | `mise activate bash` in terminals, and mise's directory and its shims on `PATH` in the non-interactive shells that read it.                                       |
| fish  | `~/.config/fish/config.fish`                                          | mise's directory and its shims on `PATH`, `mise activate fish` in terminals, and `mise activate fish --shims` otherwise.                                          |

`./scripts/bootstrap --help` lists the options.

## Troubleshooting

- If the agent says `mise: command not found` or `workbench: command not found`, the doctor's `agent-shell-path` check names the cause and the lines to add. Run `./scripts/bootstrap --configure-shell`, then quit and reopen the agent's app so it starts with the new settings. Until then, the agent can prefix commands with `mise exec --`.
- If you use bash and `agent-shell-path` warns, the agent runs commands with a non-login `bash -c`, which reads no startup file. It finds mise only when it inherited `PATH` from a terminal. Start the agent from a terminal, or have it prefix commands with `mise exec --`.
- If your agent's desktop app still cannot find mise after you configured the shell, it has not restarted. Apps launched from the Dock or a file manager read your shell's startup files only when they start, so quit the app completely and open it again.
- If `package-link` or `harnesses` reports a problem in a nested project, [repair that project's files](./adopting-workbench.md#repair-a-nested-project). `workbench project init` always targets the Git top level.
- At the Git top level, `mise install` re-links `.workbench` to the pinned release and refreshes Antigravity's copy. If `.agents/plugins/workbench` is still missing or stale, `workbench project init` reports the `postinstall` hook to use.
- If mise refuses to run because a config file is not trusted, run `mise trust --yes` in the repository.
- If `git-hooks` fails and mentions `core.hooksPath`, another tool pointed Git at its own hooks folder. Run `git config --unset core.hooksPath`, then `mise run setup`.
