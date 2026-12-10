import { View } from "nsh";
import { RippleTrimHandle } from "ely/video";
import { sample } from "../samples/video";

/** 1393 RippleTrimHandle: the trim between two clips: the trim mode, the clip out and clip in either side of a frame count to drag, and a lamp for a ripple. */
export function Demo() {
  return (
    <View class="gap-6">
      <RippleTrimHandle outgoing={sample.edit_clips[0]} incoming={sample.edit_clips[1]} frames={-6} />
      <RippleTrimHandle outgoing={sample.edit_clips[1]} incoming={sample.edit_clips[2]} frames={12} variant="solid" />
    </View>
  );
}
