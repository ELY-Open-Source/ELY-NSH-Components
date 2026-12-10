import { View } from "nsh";
import { EffectRack } from "ely/audio";
import { sample } from "../samples/audio";

/** 1349 EffectRack: a rack of effects in order: the rack with each effect's width and the space left, and a key to add an effect. */
export function Demo() {
  return (
    <View class="gap-6">
      <EffectRack effects={sample.rack_effects} widths={sample.rack_widths} total={84} />
      <EffectRack effects={sample.rack_effects} widths={sample.rack_widths} total={104} variant="ink" />
    </View>
  );
}
