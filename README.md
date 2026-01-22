# Cloud - Claude Session Retriever

A tool to find Claude Code conversations by description using AI matching.

## How it works

1. Reads Claude's conversation history from `~/.claude.json`  
2. Uses AI semantic matching to find conversations matching your description
3. Shows conversation details and attempts to resume (note: resuming may be limited due to Claude Code's session management)

## Usage

```bash
cloud "that conversation about building a rust project"
cloud "crypto trading bot discussion"
cloud "the chat where we talked about MCP servers"
```

## Architecture

- **Config Reader**: Parses Claude's `.claude.json` configuration
- **Keyword Matcher**: Simple but effective text matching 
- **Session Launcher**: Execute `claude -r <sessionId>` with best match