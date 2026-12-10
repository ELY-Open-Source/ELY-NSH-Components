import { View } from "nsh";
import { GameMinimap } from "ely/game";
import { sample } from "../samples/game";

/** 2076 GameMinimap: the map around the player: allies, foes and goals as points on a grid, with keys to zoom in and out. */
export function Demo() {
  return (
    <View class="gap-6">
      <GameMinimap points={sample.map_points} zoom={2} />
      <GameMinimap points={sample.map_points} zoom={1} variant="bubbles" />
    </View>
  );
}
