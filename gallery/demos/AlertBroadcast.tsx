import { View } from "nsh";
import { AlertBroadcast } from "ely/gov";
import { sample } from "../samples/gov";

/** 2456 AlertBroadcast: issuing a public warning: the warning level, the areas it covers, the message, the channels to send on, and a confirm before sending. */
export function Demo() {
  return (
    <View class="gap-6">
      <AlertBroadcast areas={sample.districts} />
      <AlertBroadcast areas={sample.districts} variant="bare" />
    </View>
  );
}
