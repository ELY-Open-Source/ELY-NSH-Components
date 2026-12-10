import { View } from "nsh";
import { MulticamAngles } from "ely/video";
import { sample } from "../samples/video";

/** 1404 MulticamAngles: the camera angles playing side by side with the live angle marked, and keys to cut to an angle. */
export function Demo() {
  return (
    <View class="gap-6">
      <MulticamAngles angles={sample.angles} sources={sample.angle_sources} live={0} />
      <MulticamAngles angles={sample.angles} sources={sample.angle_sources} live={2} variant="spotlight" />
    </View>
  );
}
