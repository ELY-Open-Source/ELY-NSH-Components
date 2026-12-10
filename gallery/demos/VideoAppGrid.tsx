import { View } from "nsh";
import { VideoAppGrid } from "ely/car";
import { sample } from "../samples/car";

/** 1663 VideoAppGrid: the video apps as a grid of keys, under a note that video plays only while parked. */
export function Demo() {
  return (
    <View class="gap-6">
      <VideoAppGrid apps={sample.video_apps} />
      <VideoAppGrid apps={sample.video_apps} variant="quiet" />
    </View>
  );
}
