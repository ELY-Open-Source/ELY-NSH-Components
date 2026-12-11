import { View } from "nsh";
import { WindRose } from "ely/energy";
import { sample } from "../samples/energy";

/** 2326 WindRose: a wind rose: how often the wind blows from each direction in each speed band, and the prevailing direction. */
export function Demo() {
  return (
    <View class="gap-6">
      <WindRose bands={sample.speed_bands} values={sample.rose} prevailing="WSW" />
      <WindRose bands={sample.speed_bands} values={sample.rose} prevailing="WSW" variant="outline" />
    </View>
  );
}
