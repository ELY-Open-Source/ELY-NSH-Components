import { View } from "nsh";
import { AndonBoard } from "ely/industry";
import { sample } from "../samples/industry";

/** 2238 AndonBoard: the andon board: a scrolling message line, and each station with its call state lit — fine, help, material or stop. */
export function Demo() {
  return (
    <View class="gap-6">
      <AndonBoard stations={sample.stations} calls={[0, 1, 0, 3]} messages={sample.andon_messages} />
      <AndonBoard stations={sample.stations} calls={[0, 0, 2, 0]} messages={sample.andon_messages} variant="paper" />
    </View>
  );
}
