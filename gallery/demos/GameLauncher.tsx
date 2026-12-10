import { View } from "nsh";
import { GameLauncher } from "ely/car";
import { sample } from "../samples/car";

/** 1662 GameLauncher: games to play while parked, a card each with its players, and whether a controller is linked. */
export function Demo() {
  return (
    <View class="gap-6">
      <GameLauncher games={sample.games} players={sample.game_players} connected />
      <GameLauncher games={sample.games} players={sample.game_players} variant="masonry" />
    </View>
  );
}
