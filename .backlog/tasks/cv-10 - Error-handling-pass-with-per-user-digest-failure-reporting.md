---
id: CV-10
title: Error handling pass with per-user digest failure reporting
status: Done
assignee: []
created_date: '2026-12-02T18:22:21Z'
labels:
  - backend
milestone: m-0
dependencies: []
references:
  - https://github.com/JoeyMckenzie/laravel-rust-converse-demo/pull/11
type: chore
ordinal: 10000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Make failures carry context and stop one bad recipient from failing the whole digest.
<!-- SECTION:DESCRIPTION:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged in #11. Everything returns laravel::Result with .context() where a low-level error wouldn't say what the app was doing; per-user digest failures go through laravel::report. No anyhow.
<!-- SECTION:FINAL_SUMMARY:END -->
