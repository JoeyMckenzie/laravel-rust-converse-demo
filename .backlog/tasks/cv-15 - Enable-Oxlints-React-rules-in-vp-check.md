---
id: CV-15
title: Enable Oxlint's React rules in vp check
status: Done
assignee: []
created_date: '2026-12-02T18:22:23Z'
labels:
  - tooling
  - frontend
milestone: m-0
dependencies: []
references:
  - https://github.com/JoeyMckenzie/laravel-rust-converse-demo/pull/18
type: chore
ordinal: 15000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Tighten frontend linting without running Oxlint and Oxfmt twice.
<!-- SECTION:DESCRIPTION:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged in #18. Adds Oxlint's react plugin to the existing vp check config in vite.config.ts instead of a second standalone config.
<!-- SECTION:FINAL_SUMMARY:END -->
