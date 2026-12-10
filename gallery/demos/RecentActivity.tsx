import { View } from "nsh";
import { RecentActivity } from "ely/saas";
import { sample } from "../samples/saas";

/** 1070 RecentActivity: what happened lately in an account: who did what and when, filtered by kind, with a link to the full log. */
export function Demo() {
  return (
    <View class="gap-6">
      <RecentActivity actors={sample.people} actions={sample.activity_actions} kinds={sample.activity_kinds} times={sample.activity_times} />
      <RecentActivity actors={sample.people} actions={sample.activity_actions} kinds={sample.activity_kinds} times={sample.activity_times} variant="lines" />
    </View>
  );
}
