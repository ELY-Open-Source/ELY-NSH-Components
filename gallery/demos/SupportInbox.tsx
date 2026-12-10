import { View } from "nsh";
import { SupportInbox } from "ely/saas";
import { sample } from "../samples/saas";

/** 1145 SupportInbox: the tickets waiting on the team: queues by status with counts, and the queue's tickets as conversations with requester and priority, urgent ones pinned. */
export function Demo() {
  return (
    <View class="gap-6">
      <SupportInbox subjects={sample.ticket_subjects} requesters={sample.ticket_requesters} updated={sample.ticket_updated} statuses={sample.ticket_statuses} priorities={sample.ticket_priorities} />
      <SupportInbox subjects={sample.ticket_subjects} requesters={sample.ticket_requesters} updated={sample.ticket_updated} statuses={sample.ticket_statuses} priorities={sample.ticket_priorities} variant="dense" />
    </View>
  );
}
