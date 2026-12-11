import { View } from "nsh";
import { SystemPromptEditor } from "ely/ai";
import { sample } from "../samples/ai";

/** 2543 SystemPromptEditor: the system prompt: the text with an estimate of its tokens, the variables it fills in, whether it is saved, and a key to save it. */
export function Demo() {
  return (
    <View class="gap-6">
      <SystemPromptEditor value={sample.system_prompt} variables={sample.prompt_vars} max={8000} saved />
      <SystemPromptEditor value={sample.system_prompt} variables={sample.prompt_vars} max={8000} variant="grow" />
    </View>
  );
}
