import { View } from "nsh";
import { PipelineRunList } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1179 PipelineRunList: recent pipeline runs: a filter by result, the run durations as a trace, and a table of runs with branch, result and duration. */
export function Demo() {
  return (
    <View class="gap-6">
      <PipelineRunList names={sample.run_names} branches={sample.run_branches} states={sample.run_states} minutes={sample.run_minutes} />
      <PipelineRunList names={sample.run_names} branches={sample.run_branches} states={sample.run_states} minutes={sample.run_minutes} variant="ledger" />
    </View>
  );
}
