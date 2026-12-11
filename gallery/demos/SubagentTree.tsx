import { View } from "nsh";
import { SubagentTree } from "ely/ai";
import { sample } from "../samples/ai";

/** 2551 SubagentTree: the agents a run spawned as an outline: each agent under the one that started it, with its task, its state and the tokens it used. */
export function Demo() {
  return (
    <View class="gap-6">
      <SubagentTree agents={sample.sub_agents} depths={[0, 1, 1, 2, 1]} tasks={sample.sub_tasks} states={sample.sub_states} tokens={sample.sub_tokens} />
      <SubagentTree agents={sample.sub_agents} depths={[0, 1, 1, 2, 1]} tasks={sample.sub_tasks} states={sample.sub_states} tokens={sample.sub_tokens} variant="outline" />
    </View>
  );
}
