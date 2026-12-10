import { View } from "nsh";
import { KeyZoneMap } from "ely/audio";
import { sample } from "../samples/audio";

/** 1323 KeyZoneMap: key ranges for layered sounds: per layer its name and a two-thumb slider over the keys, with a keyboard below to try them. */
export function Demo() {
  return (
    <View class="gap-6">
      <KeyZoneMap layers={sample.layer_names} ranges={sample.layer_ranges} />
      <KeyZoneMap layers={sample.layer_names} ranges={sample.layer_ranges} variant="ink" />
    </View>
  );
}
