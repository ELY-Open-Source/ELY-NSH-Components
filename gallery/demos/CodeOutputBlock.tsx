import { View } from "nsh";
import { CodeOutputBlock } from "ely/ai";
import { sample } from "../samples/ai";

/** 2539 CodeOutputBlock: code the agent wrote with what it printed: the code with its file name and marked lines, a key to run it with a lamp while it runs, and the output filtered by level. */
export function Demo() {
  return (
    <View class="gap-6">
      <CodeOutputBlock code={sample.code_py} file="fares.py" marked={[3]} output={sample.code_output} />
      <CodeOutputBlock code={sample.code_py} file="fares.py" output={sample.code_output} running variant="bare" />
    </View>
  );
}
