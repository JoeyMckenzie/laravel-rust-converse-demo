---
id: CV-25
title: Batch bursts of @mentions into one email
status: To Do
assignee: []
created_date: '2026-12-02T18:22:27Z'
labels:
  - backend
  - email
milestone: m-5
dependencies: []
references:
  - >-
    https://ampcode.com/artifacts/converse-what-to-add-next-and-laravel-cloud-readiness-b0a59b5a-3936-4b96-9194-868d310a783c
priority: medium
type: enhancement
ordinal: 25000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Pick 5, part 1. Several mentions in a short burst send one email instead of one per message, using a debounced job (#[job(debounce_for, max_wait)]).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Several mentions of one user within the debounce window send a single email listing them
- [ ] #2 A steady stream of mentions still sends an email within max_wait
<!-- AC:END -->
