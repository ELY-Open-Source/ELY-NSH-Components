import { View } from "nsh";
import { JobBoardGov } from "ely/gov";
import { sample } from "../samples/gov";

/** 2519 JobBoardGov: the public job board: the sectors to show as chips, the matching jobs with employer, district and pay, and an apply key for the chosen job. */
export function Demo() {
  return (
    <View class="gap-6">
      <JobBoardGov sectors={sample.sectors} jobs={sample.jobs} groups={[0, 0, 1, 2, 1, 3]} />
      <JobBoardGov sectors={sample.sectors} jobs={sample.jobs} groups={[0, 0, 1, 2, 1, 3]} variant="striped" />
    </View>
  );
}
