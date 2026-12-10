import { View } from "nsh";
import { ClipThumbnailStrip } from "ely/video";
import { sample } from "../samples/video";

/** 1390 ClipThumbnailStrip: a clip's frames in a strip: one picture every few seconds with its timecode, and the count of frames. */
export function Demo() {
  return (
    <View class="gap-6">
      <ClipThumbnailStrip frames={sample.frames} times={sample.frame_times} />
      <ClipThumbnailStrip frames={sample.frames} times={sample.frame_times} variant="grid" />
    </View>
  );
}
