import { View } from "nsh";
import { TranscriptSync } from "ely/media";
import { sample } from "../samples/media";

/** 2003 TranscriptSync: an episode's words as it plays: a search over the transcript, the lines with the spoken one marked, and a press on a line to jump there. */
export function Demo() {
  return (
    <View class="gap-6">
      <TranscriptSync lines={sample.transcript} times={[0, 6, 13, 21, 30]} at={14} />
      <TranscriptSync lines={sample.transcript} times={[0, 6, 13, 21, 30]} at={2} variant="quiet" />
    </View>
  );
}
