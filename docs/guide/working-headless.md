# Working headless (CLI and MCP)

`synthcraft-mcp` runs the exact same audio engine without a window, both as a scriptable CLI and as a 75-tool MCP server.

## Command-line workflows (`synthcraft-mcp`)

```powershell
synthcraft-mcp status --json
synthcraft-mcp list-patches
synthcraft-mcp set-sequencer-length --steps 64
synthcraft-mcp load-drum-preset tr909_berlin_techno
synthcraft-mcp run-genopatch --target-preset acid_squelch --apply true
synthcraft-mcp set-perf-master --chord-enabled true --chord-mode DubMinor9 --master-enabled true
synthcraft-mcp render-wav --path loop_128bpm_8A.wav --duration-ms 2000
synthcraft-mcp export-dawproject --path session.dawproject --bars 8
```

## Folder-locked MCP server (`2026-07-28` stdio, 75 tools)

For safety, MCP mode refuses to start unless you pass both an approved read folder and an approved write folder. Both folders must already exist:

```json
{
  "mcpServers": {
    "synthcraft": {
      "command": "C:\\path\\to\\synthcraft-mcp.exe",
      "args": [
        "--automation-read-root", "D:\\AudioIn",
        "--automation-write-root", "D:\\AudioOut",
        "mcp"
      ]
    }
  }
}
```

You can also install the `.mcpb` bundle directly in Claude Desktop (it prompts you for the read and write folders during setup). Full tool list: [docs/CLI_AND_MCP.md](../CLI_AND_MCP.md).
