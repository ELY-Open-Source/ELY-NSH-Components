import { View } from "nsh";
import { ClipCreator } from "ely/video";
import { sample } from "../samples/video";

/** 1494 ClipCreator: making a clip from the stream: the picture, the stretch of the last two minutes to keep, a title, and a key to make it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ClipCreator src={sample.clip_src} />
      <ClipCreator src={sample.clip_src} variant="bare" />
    </View>
  );
}
