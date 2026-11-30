# LLM / API / MCP Boundary — Screen Notes

No AI or external agent integration is required for the core app and none is enabled by default.

## Planned boundary (architecture only)
- Versioned application services would expose: list/read/search notes, list/read folders, note metadata, structured annotation data, and permissioned create/update.
- An optional MCP adapter would sit outside the UI and call those services.
- A permission model must separate read-only, selected-note, selected-folder, create, modify and delete rights. Consequential writes require explicit user approval.

## Current status
The domain and service layers provide the read/query primitives (`list_notes`, `get_note`, `collection`, `basket_notes`, folder queries) that such an adapter would use. No versioned API types, MCP server, permission enforcement or LLM calls are implemented in this phase, and no external network calls are made by the application.
