import { View } from "nsh";
import { StepDurationBar } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1181 StepDurationBar: where a job's time went: the total as a stat, and each step as a bar laid end to end on a seconds scale. */
export function Demo() {
  return (
    <View class="gap-6">
      <StepDurationBar steps={sample.job_steps} seconds={sample.step_seconds} />
      <StepDurationBar steps={sample.job_steps} seconds={sample.step_seconds} variant="ruled" />
    </View>
  );
}
