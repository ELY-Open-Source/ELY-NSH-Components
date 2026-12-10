import { View } from "nsh";
import { CaptionsToggle } from "ely/media";
import { sample } from "../samples/media";

/** 1983 CaptionsToggle: captions on a video: a CC key that turns them on or off, the track picker, and the cue at the playhead on an ink plate. */
export function Demo() {
  return (
    <View class="gap-6">
      <CaptionsToggle tracks={sample.caption_tracks} cues={sample.cues} times={[0, 4, 9, 15]} at={5} />
      <CaptionsToggle tracks={sample.caption_tracks} cues={sample.cues} times={[0, 4, 9, 15]} at={10} variant="transcript" />
    </View>
  );
}
