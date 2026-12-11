import { View } from "nsh";
import { RelayEvents } from "ely/energy";
import { sample } from "../samples/energy";

/** 2312 RelayEvents: protection relay events: a count of trips, and the event log to filter by level and follow. */
export function Demo() {
  return (
    <View class="gap-6">
      <RelayEvents lines={sample.relay_lines} />
      <RelayEvents lines={sample.relay_lines} variant="bare" />
    </View>
  );
}
