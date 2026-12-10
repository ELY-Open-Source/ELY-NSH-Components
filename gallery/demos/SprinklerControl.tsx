import { View } from "nsh";
import { SprinklerControl } from "ely/home";
import { sample } from "../samples/home";

/** 1519 SprinklerControl: the garden sprinklers: the zones to water, the minutes per zone, and a key to run them now. */
export function Demo() {
  return (
    <View class="gap-6">
      <SprinklerControl zones={sample.zones} chosen={sample.zones_chosen} minutes={10} />
      <SprinklerControl zones={sample.zones} chosen={sample.zones_chosen} minutes={20} variant="card" />
    </View>
  );
}
