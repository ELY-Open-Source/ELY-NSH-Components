import { View } from "nsh";
import { UpNextList } from "ely/media";
import { sample } from "../samples/media";

/** 1980 UpNextList: the queue after this video: an autoplay switch over the list, the playing one ruled vermilion with bouncing bars. */
export function Demo() {
  return (
    <View class="gap-6">
      <UpNextList titles={sample.video_titles} lengths={sample.lengths} autoplay={true} />
      <UpNextList titles={sample.video_titles} lengths={sample.lengths} current={2} variant="blocks" />
    </View>
  );
}
