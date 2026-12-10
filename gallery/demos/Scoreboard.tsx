import { View } from "nsh";
import { Scoreboard } from "ely/game";
import { sample } from "../samples/game";

/** 2086 Scoreboard: the match table: both teams' scores up top, then every player's kills, deaths, assists and score, sorted by a column, the player's row picked out. */
export function Demo() {
  return (
    <View class="gap-6">
      <Scoreboard teams={sample.teams} scores={[14, 11]} rows={sample.score_rows} />
      <Scoreboard teams={sample.teams} scores={[3, 5]} rows={sample.score_rows} variant="ledger" />
    </View>
  );
}
