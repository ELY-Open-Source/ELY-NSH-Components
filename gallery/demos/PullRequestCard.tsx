import { View } from "nsh";
import { PullRequestCard } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1166 PullRequestCard: a pull request at a glance: title, number and author, its state, the reviewers, the comment count, how many checks pass, and a key to open it. */
export function Demo() {
  return (
    <View class="gap-6">
      <PullRequestCard title={sample.pr_title} number={42} author={sample.pr_author} reviewers={sample.pr_reviewers} checks={sample.pr_checks} comments={5} />
      <PullRequestCard title={sample.pr_title} number={42} author={sample.pr_author} state={2} reviewers={sample.pr_reviewers} checks={sample.pr_checks} comments={5} variant="rail" />
    </View>
  );
}
