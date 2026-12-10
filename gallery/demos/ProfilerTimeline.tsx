import { View } from "nsh";
import { ProfilerTimeline } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1214 ProfilerTimeline: frame by frame through a recording: each frame's time as a bar, a rail to step to a frame, that frame's script, layout and paint time, and how many frames ran over budget. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProfilerTimeline frames={sample.frame_times} breakdown={sample.frame_parts} budget={10} />
      <ProfilerTimeline frames={sample.frame_times} breakdown={sample.frame_parts} budget={10} variant="stacked" />
    </View>
  );
}
