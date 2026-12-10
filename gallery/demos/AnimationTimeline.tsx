import { View } from "nsh";
import { AnimationTimeline } from "ely/game";
import { sample } from "../samples/game";

/** 2169 AnimationTimeline: a clip's tracks on a frame scale: each track's keyed span as a bar, the playhead as a rule, and transport keys to play the clip. */
export function Demo() {
  return (
    <View class="gap-6">
      <AnimationTimeline tracks={sample.anim_tracks} starts={[1, 4, 8, 2]} lengths={[24, 10, 16, 30]} playhead={12} />
      <AnimationTimeline tracks={sample.anim_tracks} starts={[1, 4, 8, 2]} lengths={[24, 10, 16, 30]} playhead={20} playing variant="ruled" />
    </View>
  );
}
