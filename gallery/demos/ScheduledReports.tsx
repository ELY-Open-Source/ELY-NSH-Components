import { View } from "nsh";
import { ScheduledReports } from "ely/saas";
import { sample } from "../samples/saas";

/** 1078 ScheduledReports: reports sent on a schedule: a table of each with its cadence, recipients and next run, and a row of fields to schedule another. */
export function Demo() {
  return (
    <View class="gap-6">
      <ScheduledReports names={sample.reports} cadences={sample.report_cadences} recipients={sample.report_recipients} next={sample.report_next} />
      <ScheduledReports names={sample.reports} cadences={sample.report_cadences} recipients={sample.report_recipients} next={sample.report_next} variant="striped" />
    </View>
  );
}
