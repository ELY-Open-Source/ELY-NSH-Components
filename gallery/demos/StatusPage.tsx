import { View } from "nsh";
import { StatusPage } from "ely/saas";
import { sample } from "../samples/saas";

/** 1150 StatusPage: the service's health in public: one line for the whole, each part with its status lamp, a grid of uptime per day, and the past incidents in order. */
export function Demo() {
  return (
    <View class="gap-6">
      <StatusPage parts={sample.status_parts} states={[0, 0, 1, 0]} days={sample.status_days} uptime={sample.status_uptime} incidents={sample.incidents} times={sample.incident_times} />
      <StatusPage parts={sample.status_parts} states={[0, 2, 0, 3]} days={sample.status_days} uptime={sample.status_uptime} incidents={sample.incidents} times={sample.incident_times} variant="dots" />
    </View>
  );
}
