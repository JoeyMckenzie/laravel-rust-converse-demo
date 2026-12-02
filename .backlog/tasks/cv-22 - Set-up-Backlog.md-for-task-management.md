---
id: CV-22
title: Set up Backlog.md for task management
status: In Progress
assignee: []
created_date: '2026-12-02T18:22:26Z'
updated_date: '2026-12-02T18:26:34Z'
labels:
  - tooling
milestone: m-0
dependencies: []
priority: medium
type: chore
ordinal: 22000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Track work in .backlog/ with CV- task IDs, wire the Backlog MCP server into .mcp.json, serve the web board as an orb portal, and backfill completed work from the PR history.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 backlog init uses .backlog/ and the CV prefix
- [ ] #2 .mcp.json starts the backlog MCP server
- [ ] #3 .agents/setup installs Backlog.md and .amp/services.yaml serves the board as a portal
- [ ] #4 AGENTS.md tells agents to use Backlog for tasks
- [ ] #5 Completed PRs, open work, and research ideas are backfilled into milestones
<!-- AC:END -->
