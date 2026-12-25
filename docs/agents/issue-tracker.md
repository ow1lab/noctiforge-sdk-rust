# Issue tracker: GitHub

Issues and specs live in GitHub Issues for `ow1lab/noctiforge-sdk-rust`.
Use the `gh` CLI for all operations.

## Conventions

- Before the first issue creation of a session, verify the target with
  `gh repo view --json nameWithOwner`. The expected repo is
  `ow1lab/noctiforge-sdk-rust`; confirm with the user if it differs.
- Create: `gh issue create --title "..." --body "..."`.
  Use a heredoc for multiline bodies.
- Read: `gh issue view <number> --json number,title,body,labels,comments`.
- List: `gh issue list --state open --json number,title,body,labels,comments`.
  Apply label and state filters as needed.
- Comment: `gh issue comment <number> --body "..."`.
- Apply or remove labels: `gh issue edit <number> --add-label "..."`
  or `--remove-label "..."`.
- Close: post the explanation with `gh issue comment`, then run
  `gh issue close <number>`. Post comments separately even when an issue
  is already closed.

## Parent issues and blockers

Use GitHub's native sub-issues and issue dependencies when available.

- On gh 2.94+, create a child with `gh issue create --parent <parent> ...`,
  or link it with `gh issue edit <parent> --add-sub-issue <child>`.
- On gh 2.94+, record blockers with
  `gh issue edit <child> --add-blocked-by <blocker>`.
- With older CLI versions, use the GitHub API:
  - Sub-issue: POST `repos/ow1lab/noctiforge-sdk-rust/issues/<parent>/sub_issues`
    with `sub_issue_id=<child-db-id>`.
  - Dependency: POST
    `repos/ow1lab/noctiforge-sdk-rust/issues/<child>/dependencies/blocked_by`
    with `issue_id=<blocker-db-id>`.
  - Obtain a database ID with
    `gh api repos/ow1lab/noctiforge-sdk-rust/issues/<number> --jq .id`.
    This is not the issue number or node ID.
- If native relationships are unavailable, put `Part of #<parent>` and
  `Blocked by: #<n>, #<n>` at the top of the child body, and list children
  in the parent's task list.
- A ticket is unblocked when every blocker is closed. For native
  dependencies, read `.issue_dependencies_summary.blocked_by` from the
  issue API response; it counts open blockers.

## Pull requests as a triage surface

**PRs as a request surface: no.**

Set this to `yes` if external PRs should enter the issue triage workflow.
When enabled, use `gh pr view`, `gh pr diff`, `gh pr comment`,
`gh pr edit`, and `gh pr close` for the corresponding operations.

GitHub issues and PRs share a number space. If the type is unclear,
try `gh pr view <number>` and fall back to `gh issue view <number>`.

## Skill operations

- "Publish to the issue tracker": create a GitHub issue.
- "Fetch the relevant ticket": read the GitHub issue.

## Wayfinding operations

- Map: one issue labelled `wayfinder:map`, with Notes,
  Decisions-so-far, and Fog sections.
- Child ticket: a sub-issue of the map, labelled `wayfinder:<type>`,
  where type is `research`, `prototype`, `grilling`, or `task`.
  Use the parent/task-list fallback above if sub-issues are unavailable.
- Frontier: choose the first open child in map order with no assignee
  and no open blockers.
- Claim: `gh issue edit <number> --add-assignee @me`.
  Claiming is the session's first write.
- Resolve: comment with the answer, close the child, then add a short
  summary and link under the map's Decisions-so-far section.
