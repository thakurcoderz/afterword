import { invoke } from "@tauri-apps/api/core";

export type McpSetup = { command: string; claude_code: string | null };

export const show = () => invoke<McpSetup>("mcp_show");
export const store = () => invoke<McpSetup>("mcp_store");
