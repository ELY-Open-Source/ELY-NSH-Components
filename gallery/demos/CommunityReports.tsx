import { View } from "nsh";
import { CommunityReports } from "ely/gov";
import { sample } from "../samples/gov";

/** 2505 CommunityReports: tip-offs from the public: a search over them, each report with its latest line, time and unread count, pinned and muted ones marked. */
export function Demo() {
  return (
    <View class="gap-6">
      <CommunityReports titles={sample.report_titles} previews={sample.report_previews} times={sample.report_times} unread={[2, 0, 1, 0]} marks={[1, 0, 0, 2]} />
      <CommunityReports titles={sample.report_titles} previews={sample.report_previews} times={sample.report_times} unread={[2, 0, 1, 0]} marks={[1, 0, 0, 2]} variant="dense" />
    </View>
  );
}
