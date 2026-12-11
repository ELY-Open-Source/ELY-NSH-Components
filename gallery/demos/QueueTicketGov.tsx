import { View } from "nsh";
import { QueueTicketGov } from "ely/gov";

/** 2420 QueueTicketGov: a queue ticket: the number in big digits, how many are ahead, the wait and the window, a lamp when called, and a key to leave the queue. */
export function Demo() {
  return (
    <View class="gap-6">
      <QueueTicketGov number="A027" ahead={4} wait="12 min" window="Window 6" called={false} />
      <QueueTicketGov number="B113" ahead={0} wait="Now" window="Window 2" called={true} variant="lcd" />
    </View>
  );
}
