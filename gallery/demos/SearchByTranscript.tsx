import { View } from "nsh";
import { SearchByTranscript } from "ely/video";
import { sample } from "../samples/video";

/** 1436 SearchByTranscript: finding a moment by its words: a search, and each transcript line that matches with the words marked and its time to jump to. */
export function Demo() {
  return (
    <View class="gap-6">
      <SearchByTranscript lines={sample.transcript} times={sample.transcript_times} />
      <SearchByTranscript lines={sample.transcript} times={sample.transcript_times} variant="underline" />
    </View>
  );
}
