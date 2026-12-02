---
id: CV-3
title: Workspaces, channels, and members
status: Done
assignee: []
created_date: '2026-12-02T18:22:19Z'
labels:
  - backend
  - frontend
milestone: m-1
dependencies: []
references:
  - https://github.com/JoeyMckenzie/laravel-rust-converse-demo/pull/3
type: feature
ordinal: 3000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Signed-in users can create workspaces, add channels, and add teammates as members.
<!-- SECTION:DESCRIPTION:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged in #3. Workspace (slug route key), Channel (unique name per workspace), and a Membership join row with an owner/member Role, guarded by WorkspacePolicy.
<!-- SECTION:FINAL_SUMMARY:END -->
