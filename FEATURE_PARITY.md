# IronClaw ↔ OpenClaw Feature Parity Matrix

This document tracks feature parity between IronClaw (Rust port) and OpenClaw (TypeScript reference). It measures **what IronClaw is missing relative to OpenClaw** so a port plan can be built against it.

**Target:** OpenClaw TS `v2026.4.29` (commit `a448042c2e`)
**Source:** IronClaw `v0.11.1` (commit `ebb4ce9`)
**Last rebaselined:** 2026-05-01

**Scoping rule:** parity is measured against OpenClaw TS. There is no "out of scope" — if OpenClaw has it, it's a gap unless IronClaw implements it. Port-only additions are noted but do not count toward parity progress.

**Legend:**
- ✅ Implemented
- 🚧 Partial (in progress or incomplete)
- ❌ Not implemented
- 🔮 Planned (in scope, work not started)
- ➖ N/A (genuinely cannot apply to a Rust impl, e.g. node-llama-cpp)
- ➕ IronClaw extension beyond OpenClaw (does NOT count toward parity)

---

## 1. Architecture

| Feature | OpenClaw | IronClaw | Notes |
|---------|----------|----------|-------|
| Hub-and-spoke architecture | ✅ | ✅ | Web gateway as central hub |
| WebSocket control plane | ✅ | ✅ | Gateway with WebSocket + SSE |
| Single-user system | ✅ | ✅ | |
| Multi-agent routing | ✅ | ❌ | Workspace isolation per-agent |
| Session-based messaging | ✅ | ✅ | Per-sender sessions |
| Loopback-first networking | ✅ | 🚧 | HTTP binds 0.0.0.0 by default |
| ACP-based channel binding registry | ✅ | ❌ | Major v2026.4.x rewrite — replaces per-channel files (line.ts, matrix.ts, etc.) |
| SQLite-backed plugin state store | ✅ | ❌ | TTL, eviction, automatic isolation (v2026.4.29) |
| Active-run steering / queueing | ✅ | ❌ | `steer` mode default; drains pending Pi messages (v2026.4.29) |
| Slow-host startup diagnostics | ✅ | ❌ | Event-loop readiness checks (v2026.4.27) |
| Stale-session recovery | ✅ | ❌ | Version-scoped update caches (v2026.4.27) |

### Owner: _Unassigned_

---

## 2. Gateway System

| Feature | OpenClaw | IronClaw | Notes |
|---------|----------|----------|-------|
| Gateway control plane | ✅ | ✅ | Web gateway with 40+ API endpoints |
| HTTP endpoints for Control UI | ✅ | ✅ | Web dashboard with chat, memory, jobs, logs, extensions, routines |
| Channel connection lifecycle | ✅ | ✅ | ChannelManager + WebSocket tracker |
| Session management/routing | ✅ | ✅ | SessionManager exists |
| Configuration hot-reload | ✅ | ❌ | |
| Network modes (loopback/LAN/remote) | ✅ | 🚧 | HTTP only |
| OpenAI-compatible HTTP API | ✅ | ✅ | /v1/chat/completions, per-request `model` override |
| Canvas hosting | ✅ | ❌ | Agent-driven UI |
| Gateway lock (PID-based) | ✅ | ❌ | |
| launchd/systemd integration | ✅ | ❌ | |
| Bonjour/mDNS discovery | ✅ | ❌ | |
| Tailscale integration | ✅ | ❌ | |
| Health check endpoints | ✅ | ✅ | /api/health + /api/gateway/status |
| `doctor` diagnostics | ✅ | ❌ | Includes `--fix` for plugin index/cold registry refresh (v2026.4.25) |
| Agent event broadcast | ✅ | ✅ | SseManager (`src/channels/web/sse.rs`) wired through server.rs |
| Channel health monitor | ✅ | ❌ | Auto-restart with configurable interval |
| Presence system | ✅ | ❌ | Beacons on connect, system presence for agents |
| Authenticated `node.presence.alive` | ✅ | ❌ | Protocol event for iOS/Android last-seen (v2026.4.27) |
| Trusted-proxy auth mode | ✅ | ❌ | Header-based auth for reverse proxies |
| APNs push pipeline | ✅ | ❌ | Wake disconnected iOS nodes via push |
| Oversized payload guard | ✅ | 🚧 | HTTP webhook has 64KB body limit + Content-Length check; no chat.history cap |
| Pre-prompt context diagnostics | ✅ | ❌ | Context size logging before prompt |
| Startup diagnostics timeline | ✅ | ❌ | Tracks lifecycle and plugin-load phases (v2026.4.29) |
| Plugin metadata snapshot reuse | ✅ | ❌ | Avoid rebuilding on startup (v2026.4.27) |
| Cold manifest/capability lookups | ✅ | ❌ | Plugin index avoids broad scans (v2026.4.25) |
| `spawnedBy` on subagent broadcast | ✅ | ❌ | Subagent routing metadata (v2026.4.29) |
| Named tmux session for `gateway:watch` | ✅ | ❌ | `OPENCLAW_GATEWAY_WATCH_TMUX=0` override (v2026.4.29) |
| Read-only `doctor.memory.remHarness` RPC | ✅ | ❌ | Preview bounded REM dreaming (v2026.4.29) |

### Owner: _Unassigned_

---

## 3. Messaging Channels

> **Major architectural shift in v2026.4.x:** OpenClaw rewrote the channel system to an ACP-based binding registry. The pre-v4.x file structure (line.ts, matrix.ts, etc.) no longer exists. A correct IronClaw port needs to redesign channel internals, not delta-port from the old layout.

| Channel | OpenClaw | IronClaw | Priority | Notes |
|---------|----------|----------|----------|-------|
| CLI/REPL | ✅ | ✅ | - | rustyline + termimad markdown rendering |
| TUI | ✅ | ❌ | P1 | Full Ratatui-based TUI not implemented (REPL only) |
| HTTP webhook | ✅ | ✅ | - | axum with secret validation |
| WASM channels (sandbox) | ❌ | ➕ | - | IronClaw extension, not OpenClaw parity |
| WhatsApp | ✅ | ❌ | P1 | Baileys (Web), same-phone mode with echo detection |
| Telegram | ✅ | ✅ | - | WASM channel(MTProto), DM pairing, caption, /start, bot_username |
| Telegram super group | ✅ | ❌ | P2 | Admin-only command restrictions (v2026.4.9) |
| Discord | ✅ | ❌ | P2 | discord.js, thread parent binding inheritance |
| Discord text command parsing | ✅ | ❌ | P2 | Interactive dialog flows (v2026.4.8) |
| Discord voice channel LLM override | ✅ | ❌ | P3 | `channels.discord.voice.model` (v2026.4.25) |
| Signal | ✅ | ❌ | P2 | signal-cli |
| Slack | ✅ | ✅ | - | WASM tool |
| iMessage | ✅ | ❌ | P3 | BlueBubbles or Linq recommended |
| Linq | ✅ | ❌ | P3 | Real iMessage via API, no Mac required |
| Feishu/Lark | ✅ | ❌ | P3 | Bitable create app/field tools |
| LINE | ✅ | ❌ | P3 | |
| WebChat | ✅ | ✅ | - | Web gateway chat |
| Matrix | ✅ | ❌ | P2 | E2EE support, live approval, streaming progress edits (v2026.4.25-27) |
| Mattermost | ✅ | ❌ | P3 | Emoji reactions |
| Google Chat | ✅ | ❌ | P3 | |
| MS Teams | ✅ | ❌ | P3 | |
| Twitch | ✅ | ❌ | P3 | |
| Voice Call | ✅ | ❌ | P3 | Twilio/Telnyx, stale call reaper, pre-cached greeting |
| Nostr | ✅ | ❌ | P3 | |
| QQBot | ✅ | ❌ | P2 | Group chat with history, @-mention gating, FIFO queue, C2C streaming (v2026.4.27) |
| Yuanbao | ✅ | ❌ | P3 | Plugin (v2026.4.29) |

### Telegram-Specific Features

| Feature | OpenClaw | IronClaw | Notes |
|---------|----------|----------|-------|
| Forum topic creation | ✅ | ❌ | Create topics in forum groups |
| channel_post support | ✅ | ❌ | Bot-to-bot communication |
| User message reactions | ✅ | ❌ | Surface inbound reactions |
| sendPoll | ✅ | ❌ | Poll creation via agent |
| Cron/heartbeat topic targeting | ✅ | ❌ | Messages land in correct topic |
| Super group support | ✅ | ❌ | Admin-only command restrictions (v2026.4.9) |

### Discord-Specific Features

| Feature | OpenClaw | IronClaw | Notes |
|---------|----------|----------|-------|
| Forwarded attachment downloads | ✅ | ❌ | Fetch media from forwarded messages |
| Faster reaction state machine | ✅ | ❌ | Watchdog + debounce |
| Thread parent binding inheritance | ✅ | ❌ | Threads inherit parent routing |
| Text command parsing | ✅ | ❌ | Interactive dialog flows (v2026.4.8) |
| Voice channel LLM override | ✅ | ❌ | Per-voice-channel model selection (v2026.4.25) |

### Slack-Specific Features

| Feature | OpenClaw | IronClaw | Notes |
|---------|----------|----------|-------|
| Streaming draft replies | ✅ | ❌ | Partial replies via draft message updates |
| Configurable stream modes | ✅ | ❌ | Per-channel stream behavior |
| Thread ownership | ✅ | ❌ | Thread-level ownership tracking |

### WhatsApp-Specific Features

| Feature | OpenClaw | IronClaw | Notes |
|---------|----------|----------|-------|
| `/tts latest` read-aloud | ✅ | ❌ | Duplicate suppression, session-scoped auto-TTS (v2026.4.25) |

### Matrix-Specific Features

| Feature | OpenClaw | IronClaw | Notes |
|---------|----------|----------|-------|
| Live approval with exec metadata | ✅ | ❌ | Chunked fallback, thread targeting (v2026.4.27) |
| Streaming tool-progress updates | ✅ | ❌ | Live preview edits (v2026.4.27) |
| E2EE setup flow | ✅ | ❌ | `openclaw matrix encryption setup` (v2026.4.26) |

### Channel Features

| Feature | OpenClaw | IronClaw | Notes |
|---------|----------|----------|-------|
| DM pairing codes | ✅ | ✅ | `ironclaw pairing list/approve`, host APIs |
| Allowlist/blocklist | ✅ | 🚧 | allow_from + pairing store |
| Self-message bypass | ✅ | ❌ | Own messages skip pairing |
| Mention-based activation | ✅ | ✅ | bot_username + respond_to_all_group_messages |
| Per-group tool policies | ✅ | ❌ | Allow/deny specific tools |
| Thread isolation | ✅ | ✅ | Separate sessions per thread |
| Per-channel media limits | ✅ | 🚧 | Caption support for media; no size limits |
| Typing indicators | ✅ | 🚧 | TUI + Telegram typing/actionable status prompts; richer parity pending |
| Per-channel ackReaction config | ✅ | ❌ | Customizable acknowledgement reactions |
| Group session priming | ✅ | ❌ | Member roster injected for context |
| Sender_id in trusted metadata | ✅ | ❌ | Exposed in system metadata |
| Non-image attachments via `chat.send` | ✅ | ❌ | Stage as agent-readable media paths (v2026.4.27) |
| Generic account TTS resolution (Feishu/QQBot) | ✅ | ❌ | (v2026.4.25) |
| Deep-merge account TTS overrides | ✅ | ❌ | Feishu/QQBot (v2026.4.27) |

### Owner: _Unassigned_

---

## 4. CLI Commands

| Command | OpenClaw | IronClaw | Priority | Notes |
|---------|----------|----------|----------|-------|
| `run` (agent) | ✅ | ✅ | - | Default command |
| `tool install/list/remove` | ✅ | ✅ | - | WASM tools |
| `gateway start/stop` | ✅ | ❌ | P2 | |
| `onboard` (wizard) | ✅ | ✅ | - | Interactive setup |
| `tui` | ✅ | ❌ | P1 | REPL exists; full Ratatui TUI does not |
| `config` | ✅ | ✅ | - | Read/write config |
| `channels` | ✅ | ❌ | P2 | Channel management |
| `models` | ✅ | ❌ | P2 | TUI has model selector; no `models` CLI subcommand |
| `status` | ✅ | ✅ | - | System status (enriched session details) |
| `agents` | ✅ | ❌ | P3 | Multi-agent management |
| `sessions` | ✅ | ❌ | P3 | Session listing (shows subagent models) |
| `memory` | ✅ | ✅ | - | Memory search CLI |
| `skills` | ✅ | ✅ | - | Skills tools + web API endpoints (install, list, activate) |
| `pairing` | ✅ | ✅ | - | list/approve, account selector |
| `nodes` | ✅ | ❌ | P3 | Device management, remove/clear flows |
| `plugins` | ✅ | ❌ | P3 | Plugin management |
| `plugins registry` | ✅ | ❌ | P3 | Persisted-registry inspection (v2026.4.25) |
| `plugins list` (cold snapshot) | ✅ | ❌ | P3 | Cold registry snapshot default (v2026.4.25) |
| `/plugins enable` / `/plugins disable` | ✅ | ❌ | P3 | Chat slash commands (v2026.4.25) |
| `hooks` | ✅ | ✅ | P2 | Lifecycle hooks |
| `cron` | ✅ | ❌ | P2 | Scheduled jobs (model/thinking fields in edit) |
| `webhooks` | ✅ | ❌ | P3 | Webhook config |
| `message send` | ✅ | ❌ | P2 | Send to channels |
| `browser` | ✅ | ❌ | P3 | Browser automation |
| `browser start --headless` | ✅ | ❌ | P3 | One-shot managed browser launch (v2026.4.25) |
| `sandbox` | ✅ | ✅ | - | WASM sandbox |
| `doctor` | ✅ | ❌ | P2 | Diagnostics; `--fix` for plugin index refresh (v2026.4.25) |
| `logs` | ✅ | ❌ | P3 | Query logs |
| `update` | ✅ | ❌ | P3 | Self-update |
| `completion` | ✅ | ❌ | P3 | Shell completion |
| `migrate` | ✅ | ❌ | P2 | Plan, dry-run, JSON, backup; bundled Hermes + Claude importers (v2026.4.26) |
| `matrix encryption setup` | ✅ | ❌ | P2 | Matrix E2EE enabling/verification (v2026.4.27) |
| `infer image generate --background` | ✅ | ❌ | P3 | (v2026.4.25) |
| `infer image edit --background` | ✅ | ❌ | P3 | (v2026.4.25) |
| `/tts audio`, `/tts status`, `/tts persona` | ✅ | ❌ | P2 | Voice overrides (v2026.4.25) |
| `/subagents spawn` | ✅ | ❌ | P3 | Spawn subagents from chat |
| `/export-session` | ✅ | ❌ | P3 | Export current session transcript |
| `OPENCLAW_SKIP_ONBOARDING` env | ✅ | ❌ | P3 | Automated installs (v2026.4.29) |
| TUI Crestodian (interactive) | ✅ | ❌ | P3 | First-run setup, local planner fallback (v2026.4.25) |

### Owner: _Unassigned_

---

## 5. Agent System

| Feature | OpenClaw | IronClaw | Notes |
|---------|----------|----------|-------|
| Pi agent runtime | ✅ | ➖ | IronClaw uses custom runtime |
| RPC-based execution | ✅ | ✅ | Orchestrator/worker pattern |
| Multi-provider failover | ✅ | ✅ | `FailoverProvider` tries providers sequentially on retryable errors |
| Per-sender sessions | ✅ | ✅ | |
| Global sessions | ✅ | ❌ | Optional shared context |
| Session pruning | ✅ | ❌ | Auto cleanup old sessions |
| Context compaction | ✅ | ✅ | Auto summarization |
| Post-compaction read audit | ✅ | ❌ | Layer 3: workspace rules appended to summaries |
| Post-compaction context injection | ✅ | ❌ | Workspace context as system event |
| `maxActiveTranscriptBytes` preflight | ✅ | ❌ | Opt-in compaction trigger (v2026.4.26) |
| Custom system prompts | ✅ | ✅ | Template variables, safety guardrails |
| Skills (modular capabilities) | ✅ | ✅ | Prompt-based skills with trust gating, attenuation, activation criteria, catalog, selector |
| Skill routing blocks | ✅ | 🚧 | ActivationCriteria (keywords, patterns, tags) but no "Use when / Don't use when" blocks |
| Skill path compaction | ✅ | ❌ | ~ prefix to reduce prompt tokens |
| Thinking modes (low/med/high) | ✅ | ❌ | Configurable reasoning depth |
| Per-model thinkingDefault override | ✅ | ❌ | Override thinking level per model |
| Block-level streaming | ✅ | ❌ | |
| Tool-level streaming | ✅ | ❌ | |
| Z.AI tool_stream | ✅ | ❌ | Real-time tool call streaming |
| Plugin tools | ✅ | ✅ | WASM tools |
| Tool policies (allow/deny) | ✅ | ✅ | |
| Exec approvals (`/approve`) | ✅ | ✅ | TUI approval overlay |
| Elevated mode | ✅ | ❌ | Privileged execution |
| Subagent support | ✅ | ✅ | Task framework |
| `/subagents spawn` command | ✅ | ❌ | Spawn from chat |
| Spawned subagent routing metadata | ✅ | ❌ | `spawnedBy` on chat/broadcast (v2026.4.29) |
| Auth profiles | ✅ | ❌ | Multiple auth strategies |
| Generic API key rotation | ✅ | ❌ | Rotate keys across providers |
| Stuck loop detection | ✅ | ❌ | Exponential backoff on stuck agent loops |
| llms.txt discovery | ✅ | ❌ | Auto-discover site metadata |
| Multiple images per tool call | ✅ | ❌ | Single tool call, multiple images |
| URL allowlist (web_search/fetch) | ✅ | ❌ | Restrict web tool targets |
| suppressToolErrors config | ✅ | ❌ | Hide tool errors from user |
| Intent-first tool display | ✅ | ❌ | Details and exec summaries |
| Transcript file size in status | ✅ | ❌ | Show size in session status |
| Inferred follow-up commitments | ✅ | ❌ | Hidden batched extraction, per-agent/channel scoping, heartbeat delivery (v2026.4.29) |
| Active-run queueing (`steer` mode) | ✅ | ❌ | 500ms followup fallback debounce (v2026.4.29) |
| `messages.visibleReplies` enforcement | ✅ | ❌ | Visible output through `message(action=send)` (v2026.4.29) |
| `activation.onStartup` plugin metadata | ✅ | ❌ | Explicit startup behavior declaration (v2026.4.27) |
| Per-agent TTS overrides | ✅ | ❌ | `agents.list[].tts` (v2026.4.26) |
| Before-agent-finalize hooks | ✅ | ❌ | Bounded native permission fingerprints (v2026.4.25) |
| Per-agent voices / `/tts persona` | ✅ | ❌ | Provider-aware TTS personas (v2026.4.25) |

### Owner: _Unassigned_

---

## 6. Model & Provider Support

| Provider | OpenClaw | IronClaw | Priority | Notes |
|----------|----------|----------|----------|-------|
| NEAR AI | ✅ | ✅ | - | Primary IronClaw provider |
| Anthropic (Claude) | ✅ | ✅ | - | Direct provider via rig::providers::anthropic + NEAR AI proxy |
| OpenAI | ✅ | ✅ | - | Direct provider via rig + NEAR AI proxy |
| AWS Bedrock | ✅ | ❌ | P2 | Includes Opus 4.7 thinking parity (v2026.4.29) |
| Google Gemini | ✅ | ❌ | P2 | |
| NVIDIA API | ✅ | ❌ | P2 | API-key onboarding, static catalog, literal model-ref picker (v2026.4.29) |
| OpenRouter | ✅ | ✅ | - | Via OpenAI-compatible provider (RigAdapter) |
| DeepInfra | ✅ | ❌ | P2 | Bundled provider with dynamic OAI-compat discovery, image gen/edit, image/audio understanding, TTS, embeddings (v2026.4.27) |
| Cerebras | ✅ | ❌ | P2 | Bundled plugin with onboarding, static catalog, manifest endpoint metadata (v2026.4.26) |
| Tinfoil (private inference) | ❌ | ➕ | - | IronClaw extension, not OpenClaw parity |
| OpenAI-compatible (generic) | ❌ | ➕ | - | IronClaw extension |
| Ollama (local) | ✅ | ✅ | - | via `rig::providers::ollama` (full support) |
| Perplexity | ✅ | ❌ | P3 | Freshness parameter for web_search |
| MiniMax | ✅ | ❌ | P3 | Regional endpoint selection |
| GLM-5 | ✅ | ❌ | P3 | |
| Qianfan | ✅ | ❌ | P3 | Manifest-backed (v2026.4.27) |
| Xiaomi (chat) | ✅ | ❌ | P3 | |
| Mistral | ✅ | ❌ | P3 | |
| Moonshot | ✅ | ❌ | P3 | |
| DeepSeek | ✅ | ❌ | P3 | |
| StepFun | ✅ | ❌ | P3 | |
| node-llama-cpp | ✅ | ➖ | - | N/A for Rust |
| llama.cpp (native) | ❌ | 🔮 | P3 | Rust bindings |

### TTS / Speech Providers

| Provider | OpenClaw | IronClaw | Priority | Notes |
|----------|----------|----------|----------|-------|
| Edge TTS | ✅ | ❌ | P3 | |
| OpenAI TTS | ✅ | ❌ | P3 | |
| Azure Speech | ✅ | ❌ | P3 | Speech-resource auth, native Ogg/Opus voice-note, telephony (v2026.4.25) |
| Xiaomi MiMo TTS | ✅ | ❌ | P3 | MP3/WAV + voice-note Opus transcoding (v2026.4.25) |
| Inworld | ✅ | ❌ | P3 | Streaming TTS, voice listing, voice-note, PCM telephony (v2026.4.25) |
| Volcengine/BytePlus Seed Speech | ✅ | ❌ | P3 | Native Ogg/Opus voice-note (v2026.4.25) |
| Local CLI TTS | ✅ | ❌ | P3 | File/stdout input, voice-note Opus (v2026.4.25) |
| ElevenLabs v3 | ✅ | ❌ | P3 | (v2026.4.25) |

### Image / Video Providers

| Feature | OpenClaw | IronClaw | Priority | Notes |
|---------|----------|----------|----------|-------|
| LiteLLM image generation | ✅ | ❌ | P3 | (v2026.4.25) |
| Seedance 2.0 reference-to-video | ✅ | ❌ | P3 | Multi-image/video/audio reference input (v2026.4.25) |

### Model Features

| Feature | OpenClaw | IronClaw | Notes |
|---------|----------|----------|-------|
| Auto-discovery | ✅ | ❌ | |
| Failover chains | ✅ | ✅ | `FailoverProvider` with configurable `fallback_model` |
| Cooldown management | ✅ | ✅ | Lock-free per-provider cooldown |
| Per-session model override | ✅ | ✅ | Model selector in TUI/REPL |
| Model selection UI | ✅ | ✅ | TUI keyboard shortcut |
| Per-model thinkingDefault | ✅ | ❌ | Override thinking level per model in config |
| 1M context beta header | ✅ | ❌ | Anthropic extended context support |
| Manifest-backed model catalog | ✅ | ❌ | Reusable provider catalog builders (v2026.4.27) |
| Model suppression | ✅ | ❌ | Prevent stale inline Codex bypassing manifest blocks (v2026.4.29) |
| `modelCatalog.aliases` / `.suppressions` | ✅ | ❌ | Plugin manifest wiring (v2026.4.27) |

### Owner: _Unassigned_

---

## 7. Media Handling

| Feature | OpenClaw | IronClaw | Priority | Notes |
|---------|----------|----------|----------|-------|
| Image processing (Sharp) | ✅ | ❌ | P2 | Resize, format convert |
| Configurable image resize dims | ✅ | ❌ | P2 | Per-agent dimension config |
| Image generation | ✅ | ❌ | P2 | DeepInfra, LiteLLM (v2026.4.25-27) |
| Image editing | ✅ | ❌ | P3 | DeepInfra (v2026.4.27) |
| Multiple images per tool call | ✅ | ❌ | P2 | Single tool invocation, multiple images |
| Audio transcription | ✅ | ❌ | P2 | |
| Audio understanding | ✅ | ❌ | P2 | DeepInfra (v2026.4.27) |
| Voice notes (Ogg/Opus) | ✅ | ❌ | P3 | Azure, Volcengine, Xiaomi, Inworld TTS (v2026.4.25) |
| Voice note Opus transcoding | ✅ | ❌ | P3 | Local CLI / Inworld / Xiaomi (v2026.4.25) |
| Video generation | ✅ | ❌ | P3 | Seedance 2.0 reference-to-video (v2026.4.25) |
| Video support (input) | ✅ | ❌ | P3 | |
| PDF parsing | ✅ | ❌ | P2 | pdfjs-dist |
| MIME detection | ✅ | ❌ | P2 | |
| Media caching | ✅ | ❌ | P3 | |
| Vision model integration | ✅ | ❌ | P2 | Image understanding |
| TTS (Edge TTS) | ✅ | ❌ | P3 | Text-to-speech |
| TTS (OpenAI) | ✅ | ❌ | P3 | |
| Incremental TTS playback | ✅ | ❌ | P3 | iOS progressive playback |
| Sticker-to-image | ✅ | ❌ | P3 | Telegram stickers |

### Owner: _Unassigned_

---

## 8. Plugin & Extension System

| Feature | OpenClaw | IronClaw | Notes |
|---------|----------|----------|-------|
| Dynamic loading | ✅ | ✅ | WASM modules |
| Manifest validation | ✅ | ✅ | WASM metadata |
| HTTP path registration | ✅ | ❌ | Plugin routes |
| Workspace-relative install | ✅ | ✅ | ~/.ironclaw/tools/ |
| Channel plugins | ✅ | ✅ | WASM channels |
| Auth plugins | ✅ | ❌ | |
| Memory plugins | ✅ | ❌ | Custom backends |
| Tool plugins | ✅ | ✅ | WASM tools |
| Hook plugins | ✅ | ✅ | Declarative hooks from extension capabilities |
| Provider plugins | ✅ | ❌ | |
| Plugin CLI (`install`, `list`) | ✅ | ✅ | `tool` subcommand |
| ClawHub registry | ✅ | ❌ | Discovery |
| `before_agent_start` hook | ✅ | ❌ | modelOverride/providerOverride support |
| `before_message_write` hook | ✅ | ❌ | Pre-write message interception |
| `llm_input`/`llm_output` hooks | ✅ | ❌ | LLM payload inspection |
| Plugin SDK deprecation metadata | ✅ | ❌ | Guard for legacy alias exports (v2026.4.29) |
| Bundled plugin manifest migrations | ✅ | ❌ | Explicit startup declarations (v2026.4.29) |
| Bundled-channel schema SDK | ✅ | ❌ | Explicit schema tracking (v2026.4.27) |
| Generic host hooks | ✅ | ❌ | Session state, trusted-tool policy, UI descriptors, events, cleanup (v2026.4.27) |
| Persisted plugin registry snapshot | ✅ | ❌ | Cold lookup paths (v2026.4.25) |
| Local plugin registry auto-migration | ✅ | ❌ | On package install/update (v2026.4.25) |
| Plugin registry alias normalization | ✅ | ❌ | Startup/provider enablement (v2026.4.25) |
| `OPENCLAW_PLUGIN_STAGE_DIR` | ✅ | ❌ | Layered runtime-dependency roots (v2026.4.26) |

### Owner: _Unassigned_

---

## 9. Configuration System

| Feature | OpenClaw | IronClaw | Notes |
|---------|----------|----------|-------|
| Primary config file | ✅ `~/.openclaw/openclaw.json` | ✅ `.env` | Different formats |
| JSON5 support | ✅ | ❌ | Comments, trailing commas |
| YAML alternative | ✅ | ❌ | |
| Environment variable interpolation | ✅ | ✅ | `${VAR}` |
| Config validation/schema | ✅ | ✅ | Type-safe Config struct |
| Hot-reload | ✅ | ❌ | |
| Legacy migration | ✅ | ❌ | `openclaw migrate` with Hermes/Claude importers (v2026.4.26) |
| State directory | ✅ `~/.openclaw-state/` | ✅ `~/.ironclaw/` | |
| Credentials directory | ✅ | ✅ | Session files |
| Full model compat fields in schema | ✅ | ❌ | pi-ai model compat exposed in config |
| Implicit profile widening guard | ✅ | ❌ | `alsoAllow` entries + startup warnings (v2026.4.29) |
| Deprecated implicit startup sidecar loading | ✅ | ❌ | Migration path to `activation.onStartup` (v2026.4.27) |
| Plugin compatibility warnings | ✅ | ❌ | For deprecated startup loading (v2026.4.27) |

### Owner: _Unassigned_

---

## 10. Memory & Knowledge System

| Feature | OpenClaw | IronClaw | Notes |
|---------|----------|----------|-------|
| Vector memory | ✅ | ✅ | pgvector |
| Session-based memory | ✅ | ✅ | |
| Hybrid search (BM25 + vector) | ✅ | ✅ | RRF algorithm |
| Temporal decay (hybrid search) | ✅ | ❌ | Opt-in time-based scoring factor |
| MMR re-ranking | ✅ | ❌ | Maximal marginal relevance for result diversity |
| LLM-based query expansion | ✅ | ❌ | Expand FTS queries via LLM |
| OpenAI embeddings | ✅ | ✅ | |
| Gemini embeddings | ✅ | ❌ | |
| Local embeddings | ✅ | ❌ | |
| SQLite-vec backend | ✅ | ❌ | IronClaw uses PostgreSQL |
| LanceDB backend | ✅ | ❌ | Configurable auto-capture max length |
| QMD backend | ✅ | ❌ | |
| Atomic reindexing | ✅ | ✅ | |
| Embeddings batching | ✅ | ✅ | `embed_batch` on EmbeddingProvider trait |
| Citation support | ✅ | ❌ | |
| Memory CLI commands | ✅ | ✅ | `memory search/read/write/tree/status` CLI subcommands |
| Flexible path structure | ✅ | ✅ | Filesystem-like API |
| Identity files (AGENTS.md, etc.) | ✅ | ✅ | |
| Daily logs | ✅ | ✅ | |
| Heartbeat checklist | ✅ | ✅ | HEARTBEAT.md |
| People-aware wiki | ✅ | ❌ | Canonical aliases, person cards, relationship graphs, privacy/provenance reports (v2026.4.29) |
| Per-conversation `allowedChatIds`/`deniedChatIds` | ✅ | ❌ | Selective Active Memory recall (v2026.4.29) |
| Bounded partial recall summaries on timeout | ✅ | ❌ | Temporary-transcript path recovery (v2026.4.29) |
| REM dreaming | ✅ | ❌ | Bounded REM harness (v2026.4.29) |
| `memorySearch.inputType` (asymmetric embeddings) | ✅ | ❌ | (v2026.4.26) |
| Model-specific retrieval query prefixes | ✅ | ❌ | nomic-embed-text, qwen3-embedding, mxbai-embed-large for Ollama (v2026.4.26) |

### Owner: _Unassigned_

---

## 11. Mobile Apps

| Feature | OpenClaw | IronClaw | Priority | Notes |
|---------|----------|----------|----------|-------|
| iOS app (SwiftUI) | ✅ | ❌ | P3 | |
| Android app (Kotlin) | ✅ | ❌ | P3 | |
| Apple Watch companion | ✅ | ❌ | P3 | Send/receive messages MVP |
| Gateway WebSocket client | ✅ | ❌ | P3 | |
| Camera/photo access | ✅ | ❌ | P3 | |
| Voice input | ✅ | ❌ | P3 | |
| Push-to-talk | ✅ | ❌ | P3 | |
| Location sharing | ✅ | ❌ | P3 | |
| Node pairing | ✅ | ❌ | P3 | |
| APNs push notifications | ✅ | ❌ | P3 | Wake disconnected nodes before invoke |
| Share to OpenClaw (iOS) | ✅ | ❌ | P3 | iOS share sheet integration |
| Background listening toggle | ✅ | ❌ | P3 | iOS background audio |
| iOS authenticated `node.presence.alive` | ✅ | ❌ | P3 | Last-seen fields (v2026.4.27) |
| Android authenticated `node.presence.alive` | ✅ | ❌ | P3 | After connect/background transitions (v2026.4.27) |
| Android Talk Mode (Voice tab) | ✅ | ❌ | P3 | Runtime-owned capture, foreground-service escalation (v2026.4.25) |

### Owner: _Unassigned_

---

## 12. macOS App

| Feature | OpenClaw | IronClaw | Priority | Notes |
|---------|----------|----------|----------|-------|
| SwiftUI native app | ✅ | ❌ | P3 | |
| Menu bar presence | ✅ | ❌ | P3 | Animated menubar icon |
| Bundled gateway | ✅ | ❌ | P3 | |
| Canvas hosting | ✅ | ❌ | P3 | Agent-controlled panel with placement/resizing |
| Voice wake | ✅ | ❌ | P3 | Overlay, mic picker, language selection, live meter |
| Voice wake overlay | ✅ | ❌ | P3 | Partial transcripts, adaptive delays, dismiss animations |
| Push-to-talk hotkey | ✅ | ❌ | P3 | System-wide hotkey |
| Exec approval dialogs | ✅ | ✅ | - | TUI overlay (server-side equivalent) |
| iMessage integration | ✅ | ❌ | P3 | |
| Instances tab | ✅ | ❌ | P3 | Presence beacons across instances |
| Agent events debug window | ✅ | ❌ | P3 | Real-time event inspector |
| Sparkle auto-updates | ✅ | ❌ | P3 | Appcast distribution |
| Peekaboo 3.0.0-beta4 / Commander 0.2.2 | ✅ | ❌ | P3 | (v2026.4.25) |

### Owner: _Unassigned_

---

## 13. Web Interface

| Feature | OpenClaw | IronClaw | Priority | Notes |
|---------|----------|----------|----------|-------|
| Control UI Dashboard | ✅ | ✅ | - | Web gateway with chat, memory, jobs, logs, extensions, routines |
| Channel status view | ✅ | 🚧 | P2 | Gateway status widget; full channel view pending |
| Agent management | ✅ | ❌ | P3 | |
| Model selection | ✅ | ✅ | - | TUI/REPL only; no web UI selector |
| Config editing | ✅ | ❌ | P3 | |
| Debug/logs viewer | ✅ | ✅ | - | Real-time log streaming with level/target filters |
| WebChat interface | ✅ | ✅ | - | Web gateway chat with SSE/WebSocket |
| Canvas system (A2UI) | ✅ | ❌ | P3 | Agent-driven UI, improved asset resolution |
| Control UI i18n | ✅ | ❌ | P3 | English, Chinese, Portuguese + Persian, Dutch, Vietnamese, Italian, Arabic, Thai (v2026.4.29) |
| WebChat theme sync | ✅ | ❌ | P3 | Sync with system dark/light mode |
| Partial output on abort | ✅ | ❌ | P2 | Preserve partial output when aborting |
| PWA install support | ✅ | ❌ | P2 | (v2026.4.26) |
| Web Push notifications | ✅ | ❌ | P2 | (v2026.4.26) |
| Raw config diff panel (JSON5 + redaction) | ✅ | ❌ | P3 | (v2026.4.26) |
| Quick settings dashboard responsive grid | ✅ | ❌ | P3 | Desktop/tablet/mobile (v2026.4.26) |

### Owner: _Unassigned_

---

## 14. Automation

| Feature | OpenClaw | IronClaw | Priority | Notes |
|---------|----------|----------|----------|-------|
| Cron jobs | ✅ | ✅ | - | Routines with cron trigger |
| Cron stagger controls | ✅ | ❌ | P3 | Default stagger for scheduled jobs |
| Cron finished-run webhook | ✅ | ❌ | P3 | Webhook on job completion |
| Cron `jobId` hook context | ✅ | ❌ | P3 | (v2026.4.25) |
| `cron_changed` hook (typed) | ✅ | ❌ | P3 | Gateway-owned cron lifecycle (v2026.4.26) |
| Timezone support | ✅ | ✅ | - | Via cron expressions |
| One-shot/recurring jobs | ✅ | ✅ | - | Manual + cron triggers |
| Channel health monitor | ✅ | ❌ | P2 | Auto-restart with configurable interval |
| `beforeInbound` hook | ✅ | ✅ | P2 | |
| `beforeOutbound` hook | ✅ | ✅ | P2 | |
| `beforeToolCall` hook | ✅ | ✅ | P2 | |
| `before_agent_start` hook | ✅ | ❌ | P2 | Model/provider override |
| `before_agent_finalize` hook | ✅ | ❌ | P2 | Bounded native permission fingerprints (v2026.4.25) |
| `before_message_write` hook | ✅ | ❌ | P2 | Pre-write interception |
| `onMessage` hook | ✅ | ✅ | - | Routines with event trigger |
| `onSessionStart` hook | ✅ | ✅ | P2 | |
| `onSessionEnd` hook | ✅ | ✅ | P2 | |
| `transcribeAudio` hook | ✅ | ❌ | P3 | |
| `transformResponse` hook | ✅ | ✅ | P2 | |
| `llm_input`/`llm_output` hooks | ✅ | ❌ | P3 | LLM payload inspection |
| Codex MCP hook relay | ✅ | ❌ | P3 | Native MCP `PreToolUse`/`PostToolUse`/`PermissionRequest` (v2026.4.25) |
| Bundled hooks | ✅ | ✅ | P2 | Audit + declarative rule/webhook hooks |
| Plugin hooks | ✅ | ✅ | P3 | Registered from WASM `capabilities.json` |
| Workspace hooks | ✅ | ✅ | P2 | `hooks/hooks.json` and `hooks/*.hook.json` |
| Outbound webhooks | ✅ | ✅ | P2 | Fire-and-forget lifecycle event delivery |
| Heartbeat system | ✅ | ✅ | - | Periodic execution |
| Gmail pub/sub | ✅ | ❌ | P3 | |

### Owner: _Unassigned_

---

## 15. Security Features

| Feature | OpenClaw | IronClaw | Notes |
|---------|----------|----------|-------|
| Gateway token auth | ✅ | ✅ | Bearer token auth on web gateway |
| Device pairing | ✅ | ❌ | |
| Tailscale identity | ✅ | ❌ | |
| Trusted-proxy auth | ✅ | ❌ | Header-based reverse proxy auth |
| OAuth flows | ✅ | 🚧 | NEAR AI OAuth |
| DM pairing verification | ✅ | ✅ | ironclaw pairing approve, host APIs |
| Allowlist/blocklist | ✅ | 🚧 | allow_from + pairing store |
| Per-group tool policies | ✅ | ❌ | |
| Exec approvals | ✅ | ✅ | TUI overlay |
| TLS 1.3 minimum | ✅ | ✅ | reqwest rustls |
| SSRF protection | ✅ | ✅ | WASM allowlist |
| SSRF IPv6 transition bypass block | ✅ | ❌ | Block IPv4-mapped IPv6 bypasses |
| Cron webhook SSRF guard | ✅ | ❌ | SSRF checks on webhook delivery |
| Loopback-first | ✅ | 🚧 | HTTP binds 0.0.0.0 |
| Docker sandbox | ✅ | ✅ | Orchestrator/worker containers |
| Docker sandbox GPU passthrough | ✅ | ❌ | Opt-in `sandbox.docker.gpus` (v2026.4.27) |
| Podman support | ✅ | ❌ | Alternative to Docker |
| WASM sandbox | ❌ | ➕ | IronClaw extension, not OpenClaw parity |
| Sandbox env sanitization | ✅ | 🚧 | Shell tool scrubs env vars (secret detection); docker container env sanitization partial |
| Tool policies | ✅ | ✅ | |
| Elevated mode | ✅ | ❌ | |
| Safe bins allowlist | ✅ | ❌ | Hardened path trust |
| LD*/DYLD* validation | ✅ | ❌ | |
| Path traversal prevention | ✅ | ✅ | Including config includes (OC-06) |
| Credential theft via env injection | ✅ | 🚧 | Shell env scrubbing + command injection detection; no full OC-09 defense |
| Session file permissions (0o600) | ✅ | ✅ | Session token file in `src/llm/session.rs` |
| Skill download path restriction | ✅ | ❌ | Prevent arbitrary write targets |
| Webhook signature verification | ✅ | ✅ | |
| Media URL validation | ✅ | ❌ | |
| Prompt injection defense | ✅ | ✅ | Pattern detection, sanitization |
| Leak detection | ✅ | ✅ | Secret exfiltration |
| Dangerous tool re-enable warning | ✅ | ❌ | Warn when gateway.tools.allow re-enables HTTP tools |
| OpenGrep scanning | ✅ | ❌ | Rulepack compiler, provenance, PR/full scan workflows (v2026.4.29) |
| Implicit profile widening guard | ✅ | ❌ | Restrictive profiles require explicit `alsoAllow` (v2026.4.29) |
| Outbound proxy routing | ✅ | ❌ | Strict forward-proxy validation, loopback-only Gateway bypass, IPv6 ULA (v2026.4.27) |
| Owner-only `/diagnostics` core | ✅ | ❌ | Sensitive-data preamble (v2026.4.27) |

### Owner: _Unassigned_

---

## 16. Development & Build System

| Feature | OpenClaw | IronClaw | Notes |
|---------|----------|----------|-------|
| Primary language | TypeScript | Rust | Different ecosystems |
| Build tool | tsdown | cargo | |
| Type checking | TypeScript/tsgo | rustc | |
| Linting | Oxlint | clippy | |
| Formatting | Oxfmt | rustfmt | |
| Package manager | pnpm | cargo | |
| Test framework | Vitest | built-in | |
| Coverage | V8 | tarpaulin/llvm-cov | |
| CI/CD | GitHub Actions | GitHub Actions | |
| Pre-commit hooks | prek | ❌ | |
| Docker: Chromium + Xvfb | ✅ | ❌ | Optional browser in container |
| Docker: init scripts | ✅ | ❌ | /openclaw-init.d/ support |
| Browser: extraArgs config | ✅ | ❌ | Custom Chrome launch arguments |
| Browser config for slow hosts (RPi CDP timeouts) | ✅ | ❌ | (v2026.4.25) |
| Browser `/discovery` route (frame-aware refs) | ✅ | ❌ | (v2026.4.25) |
| Browser safe tab URLs + CDP role snapshots | ✅ | ❌ | Cursor-clickable detection (v2026.4.29) |
| OpenTelemetry semantic conventions (GenAI) | ✅ | ❌ | Opt-in (v2026.4.25) |
| Diagnostics-prometheus bundled plugin | ✅ | ❌ | Protected gateway scrape route (v2026.4.25) |
| GenAI token usage / model-call duration metrics | ✅ | ❌ | Bounded attributes (v2026.4.25) |
| Agent harness lifecycle OTEL spans | ✅ | ❌ | Duration metrics (v2026.4.25) |
| W3C `traceparent` propagation | ✅ | ❌ | Trace context to providers (v2026.4.25) |
| Bounded telemetry exporter health diagnostics | ✅ | ❌ | (v2026.4.25) |
| Memory pressure spans + histograms | ✅ | ❌ | Bounded (v2026.4.25) |
| Exec-process diagnostics (`openclaw.exec` spans) | ✅ | ❌ | (v2026.4.25) |
| `OPENCLAW_OTEL_PRELOADED=1` for SDK reuse | ✅ | ❌ | (v2026.4.25) |
| Signal-specific OTLP endpoint overrides | ✅ | ❌ | Config/env (v2026.4.25) |
| Central compatibility registry | ✅ | ❌ | Dated owners, replacements, three-month removal (v2026.4.25) |
| Codex app-server 0.125.0+ | ✅ | ❌ | Native MCP hook relay (v2026.4.25) |
| Workspace runtime/plugin/tooling refresh | ✅ | ❌ | ACP, Pi, AWS SDK, TypeBox, pnpm, oxlint, jsdom, pdfjs, ciao (v2026.4.29) |

### Owner: _Unassigned_

---

## Major Architectural Shifts (v2026.4.1 → v2026.4.29)

These are not single rows in the matrix — they are subsystem rewrites that block delta porting. Per the mylobsterpp port lessons, each requires re-deriving IronClaw's abstraction, not file-by-file translation.

1. **Channel system → ACP-based binding registry.** The pre-v4.x per-channel file structure (`line.ts`, `matrix.ts`, etc.) was replaced by a central binding registry with account-id resolution, peer-kind matching, session-key handling, and bound-account read paths. IronClaw's `src/channels/` module needs a redesign to mirror this, not a per-channel feature add.
2. **Plugin system → explicit `activation.onStartup` migration.** Implicit startup sidecar loading is deprecated. Migration tooling (`openclaw migrate`), compatibility warnings, plugin SDK deprecation metadata, and bundled-channel schema SDK all turn on this contract. Touches plugin discovery, registry, and SDK surface together.
3. **Provider catalogs → manifest-backed builders.** Qianfan, Xiaomi, NVIDIA, Cerebras, Mistral, Moonshot, DeepSeek, StepFun moved out of inline catalog code into manifest-owned builders. New providers (DeepInfra, NVIDIA, Cerebras) plug in through the same builder. IronClaw's `src/llm/` providers are inline today — porting individual providers without the builder layer creates churn.
4. **Active-run steering / queueing model.** Default `steer` mode, active-run queueing, 500ms followup debounce, `messages.visibleReplies` enforcement, and inferred follow-up commitments together change how the agent loop sequences work. Affects `src/agent/agent_loop.rs`, dispatcher, scheduler.
5. **People-aware wiki / Active Memory architecture.** Canonical aliases, person cards, relationship graphs, per-conversation `allowedChatIds`/`deniedChatIds`, bounded partial recall on timeout, and REM dreaming together represent a new memory layer above today's hybrid search. IronClaw's `src/workspace/` would need a person-graph layer.
6. **Telemetry as a first-class plane.** OTEL semconv, GenAI metrics, exec-process spans, traceparent propagation, prometheus bundled plugin, model-call started/ended hooks. Currently IronClaw has `tracing` macros but no OTEL semconv pipe.

---

## Port Plan v2026.4.29 — Ranked Priorities

This replaces the older "Implementation Priorities" list. Ranking is based on (a) what blocks further parity work and (b) what the largest user-visible OpenClaw features are at v2026.4.29.

### P0 — Architectural prerequisites (do first; later ports depend on these)
1. ACP-based channel binding registry (Architectural Shift #1)
2. Plugin SDK + `activation.onStartup` migration path + plugin compat warnings (#2)
3. Manifest-backed provider catalog framework (#3)
4. Active-run steering + queueing + visibleReplies enforcement (#4)
5. Telemetry: OTEL semconv pipe + GenAI metrics + traceparent (#6)

### P1 — High-leverage feature catch-up
- Hooks: `before_agent_start`, `before_agent_finalize`, `before_message_write`, `llm_input`/`llm_output`
- Channels: WhatsApp, Discord (with text command parsing + thread parent binding), Matrix (E2EE + live approval + streaming progress), QQBot
- TUI: full Ratatui-based TUI (currently REPL only)
- Providers: NVIDIA, DeepInfra, Cerebras, Bedrock (Opus 4.7 thinking), Gemini
- Memory: people-aware wiki layer (#5), `memorySearch.inputType` for asymmetric embeddings, model-specific retrieval prefixes
- Media: image generation, image editing, vision input, image processing (resize/format)
- Inferred follow-up commitments + spawned-subagent routing metadata
- `messages` system with visibleReplies enforcement (ties to P0 #4)

### P2 — Mid-leverage parity
- CLI: `openclaw migrate` + Hermes/Claude importers, `matrix encryption setup`, `models`, `channels`, `cron`, `message send`, `gateway start/stop`, `doctor` (incl. `--fix`), `/tts audio|status|persona`
- Web UI: PWA install + Web Push, raw config diff (JSON5 + redaction), quick settings responsive grid, partial output on abort, channel status view
- Configuration: hot-reload, JSON5 support, implicit profile widening guard, per-agent TTS overrides, `maxActiveTranscriptBytes` preflight
- Channel features: non-image attachments via `chat.send`, per-group tool policies, per-channel ackReaction, group session priming, sender_id metadata, oversized payload guard (chat.history)
- Channel health monitor with auto-restart
- Memory: temporal decay, MMR re-ranking, LLM query expansion, citation support, REM dreaming
- Security: SSRF IPv6 transition guard, cron webhook SSRF, Docker GPU passthrough, outbound proxy routing, owner-only `/diagnostics`, OpenGrep scanning
- Subagents: `/subagents spawn`, spawned subagent routing metadata
- Agent: skill routing blocks (Use when / Don't use when), skill path compaction, thinking modes + per-model `thinkingDefault`, 1M context beta header, post-compaction read audit + context injection

### P3 — Long tail
- Channels: Signal, iMessage, Linq, Feishu/Lark, LINE, Mattermost, Google Chat, MS Teams, Twitch, Voice Call, Nostr, Yuanbao
- Telegram extras: forum topic creation, channel_post, user reactions, sendPoll, cron/heartbeat topic targeting, super group support
- Mobile: iOS app, Android app, Apple Watch, APNs push, presence.alive, Android Talk Mode, Share to OpenClaw
- macOS: SwiftUI app, menu bar, voice wake, Sparkle auto-updates, Canvas hosting, Instances tab, agent events debug window
- TTS providers: Edge TTS, OpenAI TTS, Azure Speech, Xiaomi MiMo, Inworld, Volcengine, Local CLI, ElevenLabs v3
- Image/video providers: LiteLLM image, Seedance 2.0
- Discovery: Bonjour/mDNS, Tailscale identity, Trusted-proxy auth
- Auth: device pairing, auth profiles, generic API key rotation
- CLI long tail: `agents`, `sessions`, `nodes`, `plugins`, `webhooks`, `browser`, `logs`, `update`, `completion`, `/export-session`
- Other: stuck loop detection, llms.txt discovery, multiple images per tool call, URL allowlist, suppressToolErrors, intent-first tool display, transcript file size, elevated mode, safe bins allowlist, LD*/DYLD* validation, dangerous tool re-enable warning, media URL validation, skill download path restriction, Gmail pub/sub
- Build/dev: pre-commit hooks (prek equivalent), Docker Chromium+Xvfb, Docker init scripts, browser extraArgs/slow-host/`/discovery`/safe tab URLs, central compatibility registry, Signal-specific OTLP overrides

---

## Current IronClaw Divergences from OpenClaw TS

These are differences from OpenClaw TS, framed as gaps under the OpenClaw-TS-as-target rule. Some may stay divergent for good reason; that's a per-feature decision, not a blanket "out of scope." Decisions to keep a divergence should be documented per row above with rationale.

1. **Rust vs TypeScript** — implementation language. Architecturally fine.
2. **WASM sandbox vs Docker (default)** — IronClaw runs WASM as primary; OpenClaw uses Docker. Both Docker and WASM sandboxes exist in IronClaw, but priority/defaults differ.
3. **PostgreSQL + libSQL vs SQLite-vec/LanceDB/QMD** — IronClaw's storage backends do not match OpenClaw's set. Adding SQLite-vec, LanceDB, or QMD backends is a parity item in §10.
4. **NEAR AI as primary provider** — OpenClaw treats NEAR AI as one of many; IronClaw centers on it. Direct Anthropic/OpenAI/Ollama still work, but the failover defaults and onboarding flow differ.
5. **No mobile/macOS apps yet** — listed as P3 gaps in §11–§12 above.
6. **WASM channels** — IronClaw extension marked ➕. Does not contribute to parity but does not block it either.
7. **Tinfoil + generic OpenAI-compatible providers** — IronClaw extensions marked ➕.
8. **GitHub WASM tool** — IronClaw extension.
9. **Prompt-based skills with attenuation** — IronClaw style differs from OpenClaw's capability bundles. Selector pipeline (gating → scoring → budget → attenuation) is IronClaw-specific.

---

## How to Contribute

1. **Claim a section**: Edit this file and add your name/handle to the "Owner" field
2. **Create a tracking issue**: Link to GitHub issue for the feature area
3. **Update status**: Change ❌ to 🚧 when starting, ✅ when complete
4. **Add notes**: Document any design decisions or deviations

### Coordination

- Each major section should have one owner to avoid conflicts
- Owners can delegate sub-features to others
- Update this file as part of your PR
- For P0 architectural shifts, write a short design note before starting; behavior changes ripple
