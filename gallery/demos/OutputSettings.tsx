import { View } from "nsh";
import { OutputSettings } from "ely/video";
import { sample } from "../samples/video";

/** 1491 OutputSettings: the encoder output in one section: the encoder, the bitrate, and the keyframe interval. */
export function Demo() {
  return (
    <View class="gap-6">
      <OutputSettings encoders={sample.encoders} bitrate={6000} expanded />
      <OutputSettings encoders={sample.encoders} bitrate={4500} expanded variant="card" />
    </View>
  );
}
