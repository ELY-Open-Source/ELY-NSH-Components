import { View } from "nsh";
import { WaitingRoomScreen } from "ely/medical";
import { sample } from "../samples/medical";

/** 0847 WaitingRoomScreen: the screen in a waiting room: the numbers just called scrolling on a dot display with their rooms, and the queue as a table of number, room and state. */
export function Demo() {
  return (
    <View class="gap-6">
      <WaitingRoomScreen calls={sample.calls} rows={sample.queue_rows} />
      <WaitingRoomScreen calls={sample.calls} rows={sample.queue_rows} variant="paper" size="large" />
    </View>
  );
}
