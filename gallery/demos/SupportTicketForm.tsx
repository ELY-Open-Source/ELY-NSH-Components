import { View } from "nsh";
import { SupportTicketForm } from "ely/finance";
import { sample } from "../samples/finance";

/** 0471 SupportTicketForm: a support request: topic, subject, what happened and screenshots attached, sent as one ticket. */
export function Demo() {
  return (
    <View class="gap-6">
      <SupportTicketForm files={sample.ticket_files} sizes={[184000, 92000]} />
      <SupportTicketForm variant="bare" />
    </View>
  );
}
