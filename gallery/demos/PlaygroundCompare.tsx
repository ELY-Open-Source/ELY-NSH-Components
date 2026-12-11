import { View } from "nsh";
import { PlaygroundCompare } from "ely/ai";
import { sample } from "../samples/ai";

/** 2587 PlaygroundCompare: one prompt to several models: the prompt box, the answers side by side, and how long each model took. */
export function Demo() {
  return (
    <View class="gap-6">
      <PlaygroundCompare models={sample.pg_models} outputs={sample.pg_outputs} latencies={[2.4, 1.1]} />
      <PlaygroundCompare models={sample.pg_models} outputs={sample.pg_outputs} latencies={[2.4, 1.1]} variant="rows" />
    </View>
  );
}
