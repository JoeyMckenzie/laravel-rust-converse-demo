---
id: CV-23
title: Laravel Cloud dashboard setup and first deploy
status: To Do
assignee:
  - '@joey'
created_date: '2026-12-02T18:22:26Z'
labels:
  - infra
milestone: m-4
dependencies:
  - CV-16
references:
  - https://github.com/JoeyMckenzie/laravel-rust-converse-demo/pull/22
  - >-
    https://ampcode.com/artifacts/converse-what-to-add-next-and-laravel-cloud-readiness-b0a59b5a-3936-4b96-9194-868d310a783c
priority: high
type: chore
ordinal: 23000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Joey does this in the Laravel Cloud dashboard. The code changes landed in #22; these are its dashboard steps, plus Reverb, which landed after it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Build command is cargo build --release --no-default-features (npm ci and npm run build unchanged)
- [ ] #2 APP_NAME=Converse and MAIL_FROM_ADDRESS on the verified sending domain are set; TRUSTED_PROXIES and the RustFS AWS_* values are not
- [ ] #3 Cloud Email (Resend) is attached, or MAIL_MAILER=resend and RESEND_API_KEY are set
- [ ] #4 A Valkey cache is attached (REDIS_URL, CACHE_STORE=redis)
- [ ] #5 A standard (not FIFO) managed queue is attached, or a queue:work worker runs
- [ ] #6 A private Object Storage bucket is the default disk
- [ ] #7 The Scheduler toggle is on and migrate --force runs as the deploy command
- [ ] #8 Startup and readiness health checks point at /up
- [ ] #9 Reverb is attached and VITE_REVERB_* exist at build time
- [ ] #10 A deploy succeeds and a new user can register, verify by email, and post a message
<!-- AC:END -->
