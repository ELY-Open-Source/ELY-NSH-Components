import { View } from "nsh";
import { ApplicationTracker } from "ely/gov";
import { sample } from "../samples/gov";

/** 2418 ApplicationTracker: where an application stands: its case number, a bar of the stages passed, and the stages with their times and notes on a timeline. */
export function Demo() {
  return (
    <View class="gap-6">
      <ApplicationTracker case="GZ-2026-0412" stages={sample.case_stages} times={sample.case_times} notes={sample.case_notes} current={2} />
      <ApplicationTracker case="GZ-2026-0412" stages={sample.case_stages} times={sample.case_times} notes={sample.case_notes} current={2} variant="ledger" />
    </View>
  );
}
