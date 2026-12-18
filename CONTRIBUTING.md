# Contributing

StatForge separates work by ownership: CORE owns `rust-core/`, APP owns
`android-app/` except `android-app/engine-bridge/`, and PLATFORM owns the
bridge, CI, QA and shared contracts. See the agent charter in
`docs/agents/platform/MASTER_PROMPT.md` for the full ownership map and
interface rules.

Open an issue describing the task or defect and its evidence. Keep changes
focused, use a Conventional Commit title, and include an `Agent: <code>`
trailer for agent commits. Open a pull request with the task ID, verification
results and risks; do not merge failing checks. Build and test using the
available GitHub Actions workflows. Other product build instructions will be
added when those components exist.
