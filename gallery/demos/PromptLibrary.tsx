import { View } from "nsh";
import { PromptLibrary } from "ely/ai";
import { sample } from "../samples/ai";

/** 2577 PromptLibrary: saved prompts: each prompt with its version, the one picked shown in full, and a key to use it. */
export function Demo() {
  return (
    <View class="gap-6">
      <PromptLibrary names={sample.prompt_names} versions={sample.prompt_versions} texts={sample.prompt_texts} />
      <PromptLibrary names={sample.prompt_names} versions={sample.prompt_versions} texts={sample.prompt_texts} variant="bare" />
    </View>
  );
}
