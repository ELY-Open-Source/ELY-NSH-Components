import { View } from "nsh";
import { VideoTimeline } from "ely/video";
import { sample } from "../samples/video";

/** 1387 VideoTimeline: the edit's timeline: the playhead timecode and zoom keys, a rail to move the playhead, and the clips as blocks on their tracks. */
export function Demo() {
  return (
    <View class="gap-6">
      <VideoTimeline tracks={sample.edit_tracks} clips={sample.edit_clips} blocks={sample.edit_blocks} at={42} duration={180} />
      <VideoTimeline tracks={sample.edit_tracks} clips={sample.edit_clips} blocks={sample.edit_blocks} at={96} duration={180} variant="ink" />
    </View>
  );
}
