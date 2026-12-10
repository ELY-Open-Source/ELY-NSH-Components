import { View } from "nsh";
import { VideoTrack } from "ely/video";
import { sample } from "../samples/video";

/** 1388 VideoTrack: one picture track: its name with lock and hide chips, and its clips as bars along the seconds with the playhead rule. */
export function Demo() {
  return (
    <View class="gap-6">
      <VideoTrack name="V1" clips={sample.edit_clips} starts={sample.clip_starts} lengths={sample.clip_lengths} at={12} />
      <VideoTrack name="V2" clips={sample.edit_clips} starts={sample.clip_starts} lengths={sample.clip_lengths} at={20} variant="ruled" />
    </View>
  );
}
