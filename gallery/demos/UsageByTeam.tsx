import { View } from "nsh";
import { UsageByTeam } from "ely/ai";
import { sample } from "../samples/ai";

/** 2624 UsageByTeam: who uses the tokens: each team's share in a pie or donut, and a table of teams with tokens and share. */
export function Demo() {
  return (
    <View class="gap-6">
      <UsageByTeam teams={sample.teams} tokens={[42.5, 18.2, 61.9, 7.4]} />
      <UsageByTeam teams={sample.teams} tokens={[42.5, 18.2, 61.9, 7.4]} variant="pie" />
    </View>
  );
}
