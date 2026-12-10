import { View } from "nsh";
import { ContinueWatching } from "ely/media";
import { sample } from "../samples/media";

/** 1987 ContinueWatching: videos started but not finished: a strip of frames, each with a bar of how much is watched and the time left, and a key to drop it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ContinueWatching srcs={[sample.frame, sample.frame, sample.frame]} titles={sample.video_titles} watched={[0.3, 0.7, 0.1]} left={sample.lefts} />
      <ContinueWatching srcs={[sample.frame, sample.frame, sample.frame]} titles={sample.video_titles} watched={[0.5, 0.2, 0.9]} left={sample.lefts} variant="film" />
    </View>
  );
}
