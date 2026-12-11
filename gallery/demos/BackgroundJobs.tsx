import { View } from "nsh";
import { BackgroundJobs } from "ely/ai";
import { sample } from "../samples/ai";

/** 2563 BackgroundJobs: jobs the agent runs in the background: how many are running, then each job with its state, progress and time left, to retry or cancel. */
export function Demo() {
  return (
    <View class="gap-6">
      <BackgroundJobs jobs={sample.job_names} progress={[1, 0.62, 0.18, 0, 0.4]} states={[2, 1, 1, 0, 3]} etas={[0, 140, 600, 0, 0]} />
      <BackgroundJobs jobs={sample.job_names} progress={[1, 0.62, 0.18, 0, 0.4]} states={[2, 1, 1, 0, 3]} etas={[0, 140, 600, 0, 0]} variant="summary" />
    </View>
  );
}
