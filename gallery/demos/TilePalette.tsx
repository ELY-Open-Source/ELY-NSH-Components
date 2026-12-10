import { View } from "nsh";
import { TilePalette } from "ely/game";
import { sample } from "../samples/game";

/** 2167 TilePalette: the tiles to paint with: sixteen tiles of the chosen tileset on pads, the tilesets as banks, and the tile in hand named. */
export function Demo() {
  return (
    <View class="gap-6">
      <TilePalette tiles={sample.tiles} sets={sample.tilesets} />
      <TilePalette tiles={sample.tiles} sets={sample.tilesets} variant="ink" />
    </View>
  );
}
