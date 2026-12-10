import { View } from "nsh";
import { ContributorGraph } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1175 ContributorGraph: who commits and when: a switch for how many top contributors to show, their weekly commits as traces, and their avatars as a key to the full list. */
export function Demo() {
  return (
    <View class="gap-6">
      <ContributorGraph people={sample.contributors} weeks={sample.weeks} commits={sample.contributor_commits} />
      <ContributorGraph people={sample.contributors} weeks={sample.weeks} commits={sample.contributor_commits} variant="area" />
    </View>
  );
}
