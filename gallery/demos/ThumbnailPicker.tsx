import { View } from "nsh";
import { ThumbnailPicker } from "ely/media";
import { sample } from "../samples/media";

/** 2015 ThumbnailPicker: choosing a video's cover: frames pulled from the video to pick from, the chosen one marked, and a key to upload a picture instead. */
export function Demo() {
  return (
    <View class="gap-6">
      <ThumbnailPicker frames={sample.frames} />
      <ThumbnailPicker frames={sample.frames} value={2} custom={sample.frame} variant="film" />
    </View>
  );
}
