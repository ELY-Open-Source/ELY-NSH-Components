import { View } from "nsh";
import { JobLogViewer } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1180 JobLogViewer: one job's log: its steps down the side with their state, and the chosen step's output filtered by level and kept at the newest line. */
export function Demo() {
  return (
    <View class="gap-6">
      <JobLogViewer steps={sample.job_steps} states={sample.job_step_states} logs={sample.job_logs} />
      <JobLogViewer steps={sample.job_steps} states={sample.job_step_states} logs={sample.job_logs} variant="bare" />
    </View>
  );
}
