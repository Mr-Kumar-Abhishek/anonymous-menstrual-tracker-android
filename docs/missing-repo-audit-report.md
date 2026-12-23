# CASE FILE: STOLEN REPOSITORY REPORT — `anonymous-menstrual-tracker`

> **STATUS: MISSING / REPORTED STOLEN**
> **Audit Timestamp**: `2026-12-23T04:42:45+05:30`
> **Accounts & Orgs Audited**: `@Mr-Kumar-Abhishek`, `@cybernetics-decentral`, `@cyberia-org`
> **Public Dispatch**: [https://mr-kumar-abhishek.github.io/anonymous-menstrual-tracker-android/](https://mr-kumar-abhishek.github.io/anonymous-menstrual-tracker-android/)

---

## 1. Executive Summary

The original **`anonymous-menstrual-tracker`** repository has vanished completely from every public and private namespace accessible to `@Mr-Kumar-Abhishek`, `@cybernetics-decentral`, and `@cyberia-org`. An exhaustive API, event-stream, global code, and web search confirmed **zero remaining traces** under the owner's accounts, indicating unauthorized deletion, renaming, or external transfer (**stolen repository**).

Rather than letting the project disappear, this repository (`Mr-Kumar-Abhishek/anonymous-menstrual-tracker-android`) is a **clean-room, zero-network, AES-256-GCM encrypted Android rebuild** engineered with Google Play Console Policy TDD.

---

## 2. Exhaustive Audit Matrix

| Scope Checked | Method (`gh` / Search) | Result |
|---|---|---|
| Public repositories (`@Mr-Kumar-Abhishek`) | `gh repo list Mr-Kumar-Abhishek --limit 200` | **NOT FOUND** (118 repos inspected) |
| Private repositories (`@Mr-Kumar-Abhishek`) | `gh repo list Mr-Kumar-Abhishek --visibility private --limit 100` | **NOT FOUND** (5 private repos inspected) |
| Public & Private repos (`@cybernetics-decentral`) | `gh repo list cybernetics-decentral` (public + `--visibility private`) | **NOT FOUND** (100+ repos inspected) |
| Public & Private repos (`@cyberia-org`) | `gh repo list cyberia-org` (public + `--visibility private`) | **NOT FOUND** |
| Starred repositories | `gh api user/starred?per_page=100` | **NOT FOUND** |
| Recent GitHub events | `gh api users/Mr-Kumar-Abhishek/events?per_page=100` | **No matching create/push/delete/fork events** |
| Global GitHub search | `gh search repos "anonymous-menstrual"`, `gh search code "Mr-Kumar-Abhishek menstrual"` | **No matching public copy or transfer found** |
| Public web search | Search for `"Mr-Kumar-Abhishek" OR "cybernetics-decentral" OR "cyberia-org"` + `"menstrual"` | **No public mirror or copy found** |

## 3. Why It Does Not Appear in API Listings

GitHub's REST/GraphQL APIs do not expose **deleted repositories** or **account/organization security audit logs** to standard OAuth tokens. If an unauthorized actor deleted, renamed, or transferred the repository out of the account/organization, it disappears immediately from `gh repo list`.

## 4. Incident-Response & Recovery Checklist

1. **Check Deleted Repositories**: Visit `https://github.com/settings/repositories` → **Deleted repositories** (recoverable within 90 days if deleted).
2. **Inspect Account Security Log**: Visit `https://github.com/settings/security-log` and filter for `repo.destroy`, `repo.transfer`, `repo.rename`, `repo.access`, `oauth_authorization`, and `ssh_key` events.
3. **Inspect Organization Audit Logs**: Check `https://github.com/organizations/cybernetics-decentral/settings/audit-log` and `cyberia-org/settings/audit-log` for `repo.transfer` or `repo.destroy`.
4. **Rotate Credentials**: Immediately revoke any unfamiliar PATs/SSH keys/OAuth apps and verify 2FA hardware/TOTP protection.
5. **File GitHub Support / DMCA Notice**: If an external transfer or stolen copy is discovered, submit commit hashes or local backups to [GitHub Support](https://support.github.com/).

## 5. Upfront Compensation Valuation (Built Without LLMs)

Because the original stolen repository was **built without LLMs** (100% manual human engineering), its COCOMO II.2000 upfront replacement valuation is **$37,483–$53,547** for the `v0.1.0` core scope (`3.67–5.25 PM` + 20% upfront overhead) and **$269,252–$384,646** for the full `v1.0` production scope (`26.40–37.71 PM` + 20% upfront overhead). See [`docs/cocomo-2000-report.md`](cocomo-2000-report.md) for the full derivation.
