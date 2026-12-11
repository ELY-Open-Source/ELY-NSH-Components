import { View } from "nsh";
import { PromptVariables } from "ely/ai";
import { sample } from "../samples/ai";

/** 2578 PromptVariables: filling a prompt template: the variables as key and value rows, and the prompt as it reads with them filled in. */
export function Demo() {
  return (
    <View class="gap-6">
      <PromptVariables template={sample.var_template} pairs={sample.var_pairs} />
      <PromptVariables template={sample.var_template} pairs={sample.var_pairs} variant="ink" />
    </View>
  );
}
