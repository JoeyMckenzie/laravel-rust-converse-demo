---
id: CV-24
title: Error tracking through OpenTelemetry
status: To Do
assignee: []
created_date: '2026-12-02T18:22:27Z'
labels:
  - infra
  - backend
milestone: m-4
dependencies: []
references:
  - >-
    https://ampcode.com/artifacts/converse-what-to-add-next-and-laravel-cloud-readiness-b0a59b5a-3936-4b96-9194-868d310a783c
priority: low
type: feature
ordinal: 24000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Cloud's Issues page doesn't capture Laravel Rust errors yet; they only show in Logs. Turn on the opentelemetry feature (sketched for Sentry in .env.example) to get error tracking.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Errors in production reach an error tracker with request context
- [ ] #2 Local dev and tests run without an exporter configured
<!-- AC:END -->
