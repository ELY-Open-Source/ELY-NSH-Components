import { View } from "nsh";
import { PictureInPicture } from "ely/video";
import { sample } from "../samples/video";

/** 1500 PictureInPicture: a second picture over the first: the inset, the corner it sits in, its size, and a key to close it. */
export function Demo() {
  return (
    <View class="gap-6">
      <PictureInPicture src={sample.clip_src} name="Guest cam" share={25} />
      <PictureInPicture src={sample.clip_src} name="Slides" share={40} variant="bare" />
    </View>
  );
}
