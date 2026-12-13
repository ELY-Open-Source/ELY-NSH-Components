import { View } from "nsh";
import { FilmstripView } from "ely/video";
import { sample } from "../samples/video";

/** 1435 FilmstripView: the clips one after another as a filmstrip, with the clip on show and its place in the strip. */
export function Demo() {
  return (
    <View class="gap-6">
      <FilmstripView pictures={sample.clip_frames} names={sample.edit_clips} current={0} />
      <FilmstripView pictures={sample.clip_frames} names={sample.edit_clips} current={2} variant="peek" />
    </View>
  );
}
