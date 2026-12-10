import { View } from "nsh";
import { TranscriptPanel } from "ely/video";
import { sample } from "../samples/video";

/** 1479 TranscriptPanel: the transcript of an interview by speaker and time, and a key to export it. */
export function Demo() {
  return (
    <View class="gap-6">
      <TranscriptPanel speakers={sample.transcript_speakers} lines={sample.transcript} times={sample.transcript_times} host="Leo" />
      <TranscriptPanel speakers={sample.transcript_speakers} lines={sample.transcript} times={sample.transcript_times} host="Leo" variant="bubbles" />
    </View>
  );
}
