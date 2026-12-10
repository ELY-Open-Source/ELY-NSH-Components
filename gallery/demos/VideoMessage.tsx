import { View } from "nsh";
import { VideoMessage } from "ely/social";
import { sample } from "../samples/social";

/** 1849 VideoMessage: a video sent in a chat: its poster frame with the length stamped on it, the caption, and a play key that opens the player. */
export function Demo() {
  return (
    <View class="gap-6">
      <VideoMessage src={sample.video} poster={sample.photo} length="0:32" caption={sample.video_caption} />
      <VideoMessage src={sample.video} poster={sample.photo} length="1:05" caption="" variant="film" />
    </View>
  );
}
