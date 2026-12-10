import { View } from "nsh";
import { NotificationSettings } from "ely/saas";
import { sample } from "../samples/saas";

/** 1124 NotificationSettings: which events notify by which channel: a channel picked at the top, the events ticked for it, and how often a digest gathers the rest. */
export function Demo() {
  return (
    <View class="gap-6">
      <NotificationSettings channels={sample.alert_channels} events={sample.notify_events} hints={sample.notify_hints} on={sample.notify_on} />
      <NotificationSettings channels={sample.alert_channels} events={sample.notify_events} hints={sample.notify_hints} on={sample.notify_on} variant="card" />
    </View>
  );
}
