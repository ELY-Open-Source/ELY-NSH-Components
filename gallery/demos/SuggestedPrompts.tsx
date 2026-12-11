import { View } from "nsh";
import { SuggestedPrompts } from "ely/ai";
import { sample } from "../samples/ai";

/** 2541 SuggestedPrompts: prompts to start from: a heading, a card for each prompt with its topic, and a key for other ideas. */
export function Demo() {
  return (
    <View class="gap-6">
      <SuggestedPrompts prompts={sample.prompt_ideas} topics={sample.prompt_topics} />
      <SuggestedPrompts prompts={sample.prompt_ideas} topics={sample.prompt_topics} variant="masonry" />
    </View>
  );
}
