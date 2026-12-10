import { View } from "nsh";
import { VideoWatchPage } from "ely/media";
import { sample } from "../samples/media";

/** 1977 VideoWatchPage: watching a video: the player in theater mode, the title, the channel with a subscribe key, the description folded to three lines, and what plays next. */
export function Demo() {
  return (
    <View class="gap-6">
      <VideoWatchPage src={sample.video} poster={sample.frame} title={sample.video_titles[0]} channel={sample.channels[0]} description={sample.description} next={sample.video_titles} lengths={sample.lengths} />
      <VideoWatchPage src={sample.video} poster={sample.frame} title={sample.video_titles[1]} channel={sample.channels[1]} description={sample.description} next={sample.video_titles} lengths={sample.lengths} variant="inline" />
    </View>
  );
}
