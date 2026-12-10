import { View } from "nsh";
import { TicketStatusBadge } from "ely/saas";

/** 1147 TicketStatusBadge: where a ticket stands at a glance: a lamp and a word for its status, and while it is open, the time left before its response is due. */
export function Demo() {
  return (
    <View class="gap-6">
      <TicketStatusBadge status={0} due={Date.now() + 5400000} />
      <TicketStatusBadge status={2} due={Date.now() + 86400000} variant="segments" size="large" />
    </View>
  );
}
