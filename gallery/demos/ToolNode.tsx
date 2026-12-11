import { View } from "nsh";
import { ToolNode } from "ely/ai";
import { sample } from "../samples/ai";

/** 2606 ToolNode: a tool step on the board: the tool, a dot for its last result, each parameter with the value fed to it, and a key to test it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ToolNode tool="send_email" params={sample.tool_params} values={sample.tool_values} state={1} />
      <ToolNode tool="send_email" params={sample.tool_params} values={sample.tool_values} state={2} variant="cells" />
    </View>
  );
}
