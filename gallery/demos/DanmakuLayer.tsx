import { View } from "nsh";
import { DanmakuLayer } from "ely/media";
import { sample } from "../samples/media";

/** 1984 DanmakuLayer: comments that run over a video: the frame with the latest comments laid in lanes over it, a switch to hide them, their density, and a line to send one. */
export function Demo() {
  return (
    <View class="gap-6">
      <DanmakuLayer src={sample.video} title={sample.video_titles[0]} comments={sample.danmaku} />
      <DanmakuLayer src={sample.video} title={sample.video_titles[1]} comments={sample.danmaku} variant="ink" />
    </View>
  );
}
