import { View } from "nsh";
import { IssueDetail } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1173 IssueDetail: one issue: its title and number with an open or closed badge, who it is assigned to, its labels and milestone, the report, the discussion, and a key to close or reopen it. */
export function Demo() {
  return (
    <View class="gap-6">
      <IssueDetail title={sample.issue_title} number={7} report={sample.issue_report} facts={sample.issue_facts} authors={sample.review_authors} comments={sample.review_comments} times={sample.review_times} />
      <IssueDetail title={sample.issue_title} number={7} report={sample.issue_report} facts={sample.issue_facts} authors={sample.review_authors} comments={sample.review_comments} times={sample.review_times} variant="cells" />
    </View>
  );
}
