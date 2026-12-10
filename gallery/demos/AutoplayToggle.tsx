import { View } from "nsh";
import { AutoplayToggle } from "ely/media";
import { sample } from "../samples/media";

/** 1992 AutoplayToggle: what plays next on its own: the autoplay switch, the next video's frame and title, the seconds until it starts, and a cancel key. */
export function Demo() {
  return (
    <View class="gap-6">
      <AutoplayToggle autoplay={true} src={sample.frame} title={sample.video_titles[1]} seconds={8} />
      <AutoplayToggle autoplay={false} src={sample.frame} title={sample.video_titles[2]} seconds={8} variant="dot" />
    </View>
  );
}
