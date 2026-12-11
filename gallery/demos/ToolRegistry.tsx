import { View } from "nsh";
import { ToolRegistry } from "ely/ai";
import { sample } from "../samples/ai";

/** 2565 ToolRegistry: the tools an agent can call: a search over them, each tool with where it comes from, its calls this week and its state, and a key to add one. */
export function Demo() {
  return (
    <View class="gap-6">
      <ToolRegistry tools={sample.tool_names} sources={sample.tool_sources} calls={sample.tool_calls} states={sample.tool_states} />
      <ToolRegistry tools={sample.tool_names} sources={sample.tool_sources} calls={sample.tool_calls} states={sample.tool_states} variant="ledger" />
    </View>
  );
}
