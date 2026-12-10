import { View } from "nsh";
import { SessionGrid } from "ely/audio";
import { sample } from "../samples/audio";

/** 1288 SessionGrid: a session of clips: totals for tracks, clips and tempo, then the grid of clip slots with a stop key under each track. */
export function Demo() {
  return (
    <View class="gap-6">
      <SessionGrid tracks={sample.session_tracks} clips={sample.session_clips} tempo={124} />
      <SessionGrid tracks={sample.session_tracks} clips={sample.session_clips} tempo={124} variant="ink" />
    </View>
  );
}
