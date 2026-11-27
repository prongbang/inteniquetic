# Project instructions

This project is part of inteniquetic, which uses custom instructions, capabilities, and data to optimize ChatGPT for a narrower set of tasks.

## Bootes MCP rules

At the start of every session in this project, before doing project work, call `mcp__bootes__list_rules` and read the applicable rules with `mcp__bootes__get_rule`. Also call `mcp__bootes__resolve_context` with the project, task, and relevant paths to discover task-specific guidance. Follow applicable rules throughout the session, subject to higher-priority instructions. Repeat context discovery when the task or scope materially changes.

If Bootes MCP is unavailable or a call fails, tell the user that its rules could not be checked; do not claim that they were read. If the rules list is empty, record that result in the response when relevant.
