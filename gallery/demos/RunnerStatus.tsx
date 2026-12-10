import { View } from "nsh";
import { RunnerStatus } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1193 RunnerStatus: the machines that run jobs: counts of idle, busy and offline runners, a filter by state, and each runner with its lamp, labels and load trace. */
export function Demo() {
  return (
    <View class="gap-6">
      <RunnerStatus names={sample.runners} states={sample.runner_states} labels={sample.runner_labels} load={sample.runner_load} />
      <RunnerStatus names={sample.runners} states={sample.runner_states} labels={sample.runner_labels} load={sample.runner_load} variant="ink" />
    </View>
  );
}
