# KAVACH 360 repository audit

**Audit scope:** source baseline imported from `mriconic295-gif/360total` into the new `mriconic295-gif/kavach-360` repository.
**Audit date:** 2026-12-16.
**Status:** Milestone-one development foundation; not production-ready.

## 1. Existing architecture

- **Workspace:** Rust 2021 Cargo workspace with `kavach-core`, `kavach-api`, and `kavach-agent` crates.
- **Backend:** Axum 0.7 API with SQLx 0.8 and PostgreSQL; Supabase PostgreSQL is the documented system of record.
- **Frontend:** React 18, TypeScript 5, and Vite 6 dashboard.
- **Database:** One PostgreSQL migration defines organizations, memberships, devices, security events, alerts, incidents, policies, audit logs, and revocation records. Row-level security is enabled with tenant-scoped read policies.
- **Authentication:** No Rust API authentication or browser Supabase authentication is wired.
- **Deployment/configuration:** API binds to loopback by default and requires `DATABASE_URL`. The new repository includes a placeholder `.env.example` and a Rust/frontend CI workflow; Docker and VPS deployment configuration are not implemented.

## 2. Current working features

- `kavach-core` defines typed security events and deterministic starter detections. The event ingestion path also returns an explainable severity-based risk assessment.
- `kavach-api` connects to PostgreSQL and exposes `GET /health`, `POST /v1/events`, and `POST /v1/devices/{device_id}/heartbeat`.
- Event IDs are idempotent; new event rows and rule-matched alert rows are written in one transaction. Ingestion batches are limited to 1–500 records.
- `kavach-agent` is a bounded API health connectivity probe only. It does not collect host telemetry.
- The React dashboard displays static foundation/module descriptions and explicitly disclaims live protection status.
- The Rust workspace tests pass (5 core tests). The frontend production build passes after `npm ci`; existing unused-dependency warnings remain in the Rust manifests.

## 3. Broken or incomplete features

- Event ingestion and heartbeat routes have no caller authentication, device identity verification, authorization, replay protection, or rate limiting. The README correctly warns not to expose them publicly.
- Migration `0002_alert_deduplication.sql` must be applied before enabling the transactional alert insert path.
- The dashboard is static and has no API, Supabase Auth, organization, or real-statistic integration.
- Agent enrollment, endpoint telemetry collection, persistent offline queue, signed policy delivery, incident workflow, report generation, and security monitoring workers are not implemented.
- `cargo test --workspace` passes, with warnings about unused dependencies in the agent/core manifests.
- `npm run build` was attempted and could not start because `tsc` is unavailable until frontend dependencies are installed.

## 4. Missing backend integrations

- Supabase Auth/JWT verification and server-side role/tenant authorization.
- Authenticated agent enrollment, signed requests, replay prevention, and revocation checks.
- Alert creation and lifecycle persistence; incident and audit-log APIs.
- Bounded request body/input validation, API throttling, and security headers/CORS policy.
- Background job processing, durable monitoring workers, event streaming, and report generation.
- Domain/DNS/WHOIS/IP/TLS assessment services and an authorization gate for target assessments.
- Optional AI provider integration with server-side secrets, validated output, timeouts, and usage limits.

## 5. Database requirements

- Apply `migrations/0001_initial.sql` and `migrations/0002_alert_deduplication.sql` to a Supabase PostgreSQL project before starting the API.
- Validate the `SECURITY DEFINER` membership helper, database grants, and tenant policies against Supabase deployment defaults.
- Add tested role-aware write/read policies or keep all data access behind authenticated, tenant-scoped API handlers.
- Add migration integration tests and an authenticated API boundary before exposing event ingestion.
- Add migration coverage, retention/backup guidance, and any required indexes after query patterns are established.

## 6. Deployment blockers

- No authenticated production API, TLS/reverse-proxy setup, or deployment process configuration.
- No migration runner is invoked by the API; migration execution is currently documented as a manual Supabase SQL Editor step.
- Container files, frontend API integration, and production frontend environment setup are still absent.
- The frontend build requires installing the dependencies declared in `frontend/package.json`.
- No independently supervised worker processes or production readiness/health reporting exist.

## 7. Recommended architecture

Continue the existing Rust/React/Supabase design. Keep portable event models, deterministic detection, and transparent risk scoring in `kavach-core`; keep authenticated HTTP and persistence in `kavach-api`; implement device identity and bounded local buffering in `kavach-agent`. Add migrations for durable alerts and audit records, enforce organization and role checks in the API and database, and run long-lived monitoring/scanning/report work in separate supervised Rust worker processes. Integrate assessment modules only behind explicit target authorization and network-safety controls. Connect the dashboard to authenticated APIs and show actual database state, with explicit empty/unavailable states until services are configured.
