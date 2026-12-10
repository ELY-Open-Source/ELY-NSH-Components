import { View } from "nsh";
import { ReportQueue } from "ely/social";
import { sample } from "../samples/social";

/** 1908 ReportQueue: the reports waiting for a moderator: open or closed ones in a table of what, why, who reported it and when, and keep and remove keys for the row chosen. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReportQueue items={sample.report_items} reasons={sample.report_reasons} reporters={sample.people} times={sample.comment_times} />
      <ReportQueue items={sample.report_items} reasons={sample.report_reasons} reporters={sample.people} times={sample.comment_times} variant="striped" />
    </View>
  );
}
