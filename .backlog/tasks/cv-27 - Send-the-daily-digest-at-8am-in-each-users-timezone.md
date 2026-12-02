---
id: CV-27
title: Send the daily digest at 8am in each user's timezone
status: To Do
assignee: []
created_date: '2026-12-02T18:22:28Z'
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
ordinal: 27000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Pick 5, part 3. The scheduler evaluates every time in UTC, so daily_at("08:00") sends the digest at midnight Pacific. Store a timezone per user and send each digest at their local 8am.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Users have a timezone
- [ ] #2 Each user's digest goes out at 08:00 in their timezone, once a day
- [ ] #3 The digest still runs on one runner
<!-- AC:END -->
