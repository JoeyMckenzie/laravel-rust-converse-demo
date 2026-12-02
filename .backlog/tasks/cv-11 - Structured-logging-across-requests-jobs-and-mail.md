---
id: CV-11
title: Structured logging across requests, jobs, and mail
status: Done
assignee: []
created_date: '2026-12-02T18:22:22Z'
labels:
  - backend
milestone: m-0
dependencies: []
references:
  - https://github.com/JoeyMckenzie/laravel-rust-converse-demo/pull/12
type: chore
ordinal: 11000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow a request from its handler through the cache and storage into the jobs it queues and out as mail.
<!-- SECTION:DESCRIPTION:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged in #12. A log_context middleware tags every request line and its queued jobs with user, workspace, and channel; tracing macros use structured fields.
<!-- SECTION:FINAL_SUMMARY:END -->
