# Security Policy

## Supported Versions

Screen Notes is an early-stage project. Security fixes are applied to the latest commit on `main`.

| Version | Supported |
| --- | --- |
| 0.1.x (main) | Yes |
| Older commits | No |

## Reporting a Vulnerability

Please do not open a public issue for a security vulnerability.

Email jishudas329@gmail.com with:

- A description of the vulnerability and its impact
- Steps to reproduce
- Affected version or commit
- Any suggested mitigation

You should receive an acknowledgement within a few days. Once the issue is confirmed, a fix will be prepared and the reporter will be credited in the release notes unless they prefer to remain anonymous.

## Scope

Screen Notes stores notes locally in `%APPDATA%\Screen Notes\screen-notes.db`. The application does not require network access, accounts, or cloud sync at runtime. Reports about local data handling, persistence, and the Win32 platform adapter are especially welcome.

## Security Practices

- Keep dependencies pinned through `Cargo.lock` and review updates before merging.
- Do not commit secrets, tokens, or personal data to the repository.
- Treat the future LLM and MCP integration boundary as a permission boundary; any implementation must preserve read, create, modify, and delete separation.
