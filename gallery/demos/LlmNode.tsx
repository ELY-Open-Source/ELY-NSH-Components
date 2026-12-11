import { View } from "nsh";
import { LlmNode } from "ely/ai";
import { sample } from "../samples/ai";

/** 2605 LlmNode: an LLM step on the board: its name and model, the prompt it sends, its tokens in and out and its time on the last run, and a key to edit it. */
export function Demo() {
  return (
    <View class="gap-6">
      <LlmNode name={sample.node_llm} model={sample.card_model} prompt={sample.node_prompt} figures={sample.node_figures} />
      <LlmNode name={sample.node_llm} model={sample.card_model} prompt={sample.node_prompt} figures={sample.node_figures} variant="ink" />
    </View>
  );
}
