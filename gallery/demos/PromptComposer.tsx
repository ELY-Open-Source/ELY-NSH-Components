import { View } from "nsh";
import { PromptComposer } from "ely/ai";
import { sample } from "../samples/ai";

/** 2528 PromptComposer: the prompt box: a mode to pick between chat, search and agent, the box with its hint for that mode, and the key that sends. */
export function Demo() {
  return (
    <View class="gap-6">
      <PromptComposer max={4000} />
      <PromptComposer value={sample.prompt_draft} max={4000} variant="card" />
    </View>
  );
}
