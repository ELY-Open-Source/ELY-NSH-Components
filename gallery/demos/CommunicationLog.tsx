import { View } from "nsh";
import { CommunicationLog } from "ely/gov";
import { sample } from "../samples/gov";

/** 2465 CommunicationLog: the command communication log: a field to search it, every message with time, sender, receiver and channel in a ledger, and the channels busy now. */
export function Demo() {
  return (
    <View class="gap-6">
      <CommunicationLog rows={sample.radio_rows} channels={sample.channels} busy={["14", "6", "2"]} />
      <CommunicationLog rows={sample.radio_rows} channels={sample.channels} busy={["14", "6", "2"]} variant="ledger" />
    </View>
  );
}
