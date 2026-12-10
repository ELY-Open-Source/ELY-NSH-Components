import { View } from "nsh";
import { AiCompletionGhost } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1269 AiCompletionGhost: an AI code suggestion shown faint after the cursor: the code so far, the suggestion, which of the suggestions shows, the keys that accept, cycle or dismiss it, and the same actions as keys to press. */
export function Demo() {
  return (
    <View class="gap-6">
      <AiCompletionGhost before={sample.ghost_before} suggestions={sample.ghost_suggestions} />
      <AiCompletionGhost before={sample.ghost_before} suggestions={sample.ghost_suggestions} variant="ink" />
    </View>
  );
}
