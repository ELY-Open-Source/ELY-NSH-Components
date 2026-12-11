import { View } from "nsh";
import { ToolCallCard } from "ely/ai";
import { sample } from "../samples/ai";

/** 2547 ToolCallCard: one tool call: the tool and how long it took, a tag for running, done or failed, the arguments as a tree, and a key to run it again. */
export function Demo() {
  return (
    <View class="gap-6">
      <ToolCallCard tool="search_web" args={sample.tool_args} state={1} duration="0.8 s" />
      <ToolCallCard tool="read_file" args={sample.tool_args_2} state={0} duration="…" variant="text" />
    </View>
  );
}
