import { View } from "nsh";
import { PipelineGraph } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1178 PipelineGraph: a pipeline run as stages: the stages as steps with how many jobs each holds and the one in progress, then each stage's jobs as a column with their state. */
export function Demo() {
  return (
    <View class="gap-6">
      <PipelineGraph stages={sample.stages} jobs={sample.jobs} lanes={sample.job_stages} states={sample.job_states} />
      <PipelineGraph stages={sample.stages} jobs={sample.jobs} lanes={sample.job_stages} states={sample.job_states} variant="column" />
    </View>
  );
}
