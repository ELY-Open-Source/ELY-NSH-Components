import { View } from "nsh";
import { PlaytestRecorder } from "ely/game";
import { sample } from "../samples/game";

/** 2177 PlaytestRecorder: recording a playtest: the game feed with a live tag, the recording time, a record key, a key to drop a marker, and the markers dropped so far. */
export function Demo() {
  return (
    <View class="gap-6">
      <PlaytestRecorder feed={sample.video} tester={sample.players[0]} marks={sample.playtest_marks} times={sample.playtest_times} />
      <PlaytestRecorder feed={sample.video} tester={sample.players[1]} variant="bare" />
    </View>
  );
}
