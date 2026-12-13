import { View } from "nsh";
import { MediaGrid } from "ely/video";
import { sample } from "../samples/video";

/** 1426 MediaGrid: the clips as a grid of pictures with name and length; one is chosen at a time. */
export function Demo() {
  return (
    <View class="gap-6">
      <MediaGrid pictures={sample.clip_frames} names={sample.edit_clips} lengths={sample.clip_lengths_shown} />
      <MediaGrid pictures={sample.clip_frames} names={sample.edit_clips} lengths={sample.clip_lengths_shown} variant="film" />
    </View>
  );
}
