import { View } from "nsh";
import { VideoCard } from "ely/media";
import { sample } from "../samples/media";

/** 1976 VideoCard: one video in a list: its frame with the running time, the channel's avatar, the title, the channel with views and age, and a more key. */
export function Demo() {
  return (
    <View class="gap-6">
      <VideoCard src={sample.frame} title={sample.video_titles[0]} channel={sample.channels[0]} length="12:04" views={sample.views[0]} />
      <VideoCard src={sample.frame} title={sample.video_titles[1]} channel={sample.channels[1]} length="3:41" views={sample.views[1]} variant="film" />
    </View>
  );
}
