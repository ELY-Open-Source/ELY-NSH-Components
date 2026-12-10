import { View } from "nsh";
import { TeamSelect } from "ely/game";
import { sample } from "../samples/game";

/** 2133 TeamSelect: picking a side: the two teams side by side with their players and room left, a key to join each, and a key to balance the teams. */
export function Demo() {
  return (
    <View class="gap-6">
      <TeamSelect teams={sample.teams} rosters={sample.rosters} room={5} />
      <TeamSelect teams={sample.teams} rosters={sample.rosters} room={5} mine={1} variant="ink" />
    </View>
  );
}
