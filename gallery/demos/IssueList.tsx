import { View } from "nsh";
import { IssueList } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1172 IssueList: a repository's issues: a switch between open and closed with their counts, a key for a new issue, a find field, and the issues with their number and labels. */
export function Demo() {
  return (
    <View class="gap-6">
      <IssueList titles={sample.issue_titles} numbers={sample.issue_numbers} tags={sample.issue_tags} closed={sample.issue_closed} />
      <IssueList titles={sample.issue_titles} numbers={sample.issue_numbers} tags={sample.issue_tags} closed={sample.issue_closed} variant="index" />
    </View>
  );
}
