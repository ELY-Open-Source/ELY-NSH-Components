import { View } from "nsh";
import { ToolResultView } from "ely/ai";
import { sample } from "../samples/ai";

/** 2548 ToolResultView: what a tool returned: the tool and its status, the result as a tree or as text by a switch, and the facts on it: status, size and time. */
export function Demo() {
  return (
    <View class="gap-6">
      <ToolResultView tool="search_web" status="200" source={sample.tool_result} facts={sample.tool_facts} />
      <ToolResultView tool="search_web" status="200" source={sample.tool_result} facts={sample.tool_facts} variant="cells" />
    </View>
  );
}
