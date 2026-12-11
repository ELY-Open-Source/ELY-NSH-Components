import { View } from "nsh";
import { TestInputPanel } from "ely/ai";
import { sample } from "../samples/ai";

/** 2619 TestInputPanel: testing a workflow by hand: the input as JSON to edit, a key to run it with a lamp while it runs, and the output it gave. */
export function Demo() {
  return (
    <View class="gap-6">
      <TestInputPanel input={sample.test_input} output={sample.test_output} />
      <TestInputPanel input={sample.test_input} output="{}" running variant="bare" />
    </View>
  );
}
