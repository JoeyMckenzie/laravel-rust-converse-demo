---
id: CV-29
title: Rate-limit posting and uploads per user
status: To Do
assignee: []
created_date: '2026-12-02T18:22:28Z'
labels:
  - backend
milestone: m-5
dependencies: []
references:
  - >-
    https://ampcode.com/artifacts/converse-what-to-add-next-and-laravel-cloud-readiness-b0a59b5a-3936-4b96-9194-868d310a783c
priority: low
type: enhancement
ordinal: 29000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Only the auth routes (and invites) are throttled today. Add per-user Throttle limits on posting messages and uploading files.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Posting and uploading beyond the limit returns 429 with a message the composer shows
<!-- AC:END -->
