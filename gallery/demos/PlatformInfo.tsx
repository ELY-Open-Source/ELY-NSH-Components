import { View } from "nsh";
import { PlatformInfo } from "ely/travel";
import { sample } from "../samples/travel";

/** 1764 PlatformInfo: the platform to stand on: its number on a segment readout, where the train goes and stops, and a banner when the platform has changed. */
export function Demo() {
  return (
    <View class="gap-6">
      <PlatformInfo platform={sample.platform} towards={sample.towards} calling={sample.calling} />
      <PlatformInfo platform={sample.platform} towards={sample.towards} calling={sample.calling} message={sample.platform_change} variant="lcd" />
    </View>
  );
}
