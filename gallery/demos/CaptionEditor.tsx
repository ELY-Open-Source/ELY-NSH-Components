import { View } from "nsh";
import { CaptionEditor } from "ely/video";
import { sample } from "../samples/video";

/** 1478 CaptionEditor: captions to edit: the track and its cues by time, the cue under the playhead to rewrite, and keys to split or merge cues. */
export function Demo() {
  return (
    <View class="gap-6">
      <CaptionEditor tracks={sample.caption_tracks} cues={sample.cues} times={sample.cue_times} at={6} />
      <CaptionEditor tracks={sample.caption_tracks} cues={sample.cues} times={sample.cue_times} at={14} variant="overlay" />
    </View>
  );
}
