import { View } from "nsh";
import { OutageTicket } from "ely/energy";
import { sample } from "../samples/energy";

/** 2307 OutageTicket: an outage ticket: its number, where the job stands from reported to restored, its details, and a key to move it on. */
export function Demo() {
  return (
    <View class="gap-6">
      <OutageTicket id="OT-4471" stage={1} details={sample.ticket_details} />
      <OutageTicket id="OT-4502" stage={3} details={sample.ticket_details} variant="numbered" />
    </View>
  );
}
