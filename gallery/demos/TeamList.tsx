import { View } from "nsh";
import { TeamList } from "ely/saas";
import { sample } from "../samples/saas";

/** 1087 TeamList: the teams in a workspace: a search over teams listed with their member count and lead, and a key to start a new team. */
export function Demo() {
  return (
    <View class="gap-6">
      <TeamList teams={sample.teams} sizes={sample.team_counts} leads={sample.people} />
      <TeamList teams={sample.teams} sizes={sample.team_counts} leads={sample.people} variant="index" />
    </View>
  );
}
