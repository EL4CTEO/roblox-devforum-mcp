# Changelog

## 1.5.0

- `get_thread`: short posts give their unused room to long ones, so the opening post keeps its code. The default budget is 2500 tokens instead of 3500.
- Fixed: an invalid character on stdin ended the server.
- Fixed: a crash inside one tool left its call without an answer, and later calls for the same page failed too.
- Fixed: answers still being written were lost when the client closed the connection.
- Smaller tool list and current dependencies.

## 1.4.1

- Moved to `@el4cteo/roblox-devforum-mcp` on npm. Update your config to `npx -y @el4cteo/roblox-devforum-mcp`; the unscoped package is deprecated.

## 1.4.0

- Rewritten in Rust: one native binary, no Node.js runtime needed.
- Starts in ~12 ms (was ~350 ms) and idles at ~6 MB RAM (was ~60 MB).
- Faster tool calls: parsed responses are cached, and the API dump and docs index are built once.
- Fixed: functions that return several values showed `-> ()`; they now show e.g. `-> (CFrame, Vector3)`.
- Cancelled requests now stop right away instead of running to the end.
- Same 11 tools, arguments and output as 1.3.4. `npx -y roblox-devforum-mcp` still works; prebuilt binaries for Windows, macOS and Linux are also on the GitHub release.
