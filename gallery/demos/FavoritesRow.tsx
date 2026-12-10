import { View } from "nsh";
import { FavoritesRow } from "ely/home";
import { sample } from "../samples/home";

/** 1529 FavoritesRow: the favorite devices as chips that switch them, under a heading with a key to edit the row. */
export function Demo() {
  return (
    <View class="gap-6">
      <FavoritesRow names={sample.favorites} on={sample.favorites_on} />
      <FavoritesRow names={sample.favorites} on={sample.favorites_on} variant="accent" />
    </View>
  );
}
