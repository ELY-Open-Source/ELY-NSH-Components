import { View } from "nsh";
import { FrameComment } from "ely/video";
import { sample } from "../samples/video";

/** 1464 FrameComment: a comment pinned to one frame: the frame with its timecode, and the box to write and send the note. */
export function Demo() {
  return (
    <View class="gap-6">
      <FrameComment frame={sample.still} timecode="00:01:12:08" />
      <FrameComment frame={sample.still} timecode="00:03:40:16" variant="card" />
    </View>
  );
}
