import { View } from "nsh";
import { TicketDetail } from "ely/saas";
import { sample } from "../samples/saas";

/** 1146 TicketDetail: one ticket: its subject, a status menu, who asked and on what plan, and the conversation with a reply box and a key to resolve. */
export function Demo() {
  return (
    <View class="gap-6">
      <TicketDetail subject={sample.ticket_subjects[0]} status={0} requester={sample.ticket_requester} authors={sample.ticket_authors} messages={sample.ticket_messages} times={sample.ticket_times} />
      <TicketDetail subject={sample.ticket_subjects[1]} status={1} requester={sample.ticket_requester} authors={sample.ticket_authors} messages={sample.ticket_messages} times={sample.ticket_times} variant="margin" />
    </View>
  );
}
