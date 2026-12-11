import { View } from "nsh";
import { McpServerList } from "ely/ai";
import { sample } from "../samples/ai";

/** 2567 McpServerList: the MCP servers connected: each server with its address, a dot for connected, connecting or failed, and a switch to turn it on, with a key to add a server. */
export function Demo() {
  return (
    <View class="gap-6">
      <McpServerList servers={sample.mcp_servers} urls={sample.mcp_urls} states={[0, 0, 1, 2]} enabled={[0, 1, 2]} />
      <McpServerList servers={sample.mcp_servers} urls={sample.mcp_urls} states={[0, 0, 1, 2]} enabled={[0, 1, 2]} variant="dot" />
    </View>
  );
}
