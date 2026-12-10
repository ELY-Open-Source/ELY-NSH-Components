import { View } from "nsh";
import { QueueNumber } from "ely/medical";
import { sample } from "../samples/medical";

/** 0842 QueueNumber: a patient's place in the queue: their number large on segments, the number being served now, how many are ahead, and the room to go to. */
export function Demo() {
  return (
    <View class="gap-6">
      <QueueNumber mine="A12" serving="A09" ahead={3} room={sample.rooms[0]} />
      <QueueNumber mine="B04" serving="B04" ahead={0} room={sample.rooms[1]} variant="lcd" size="large" />
    </View>
  );
}
