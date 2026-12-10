import { View } from "nsh";
import { IncidentBanner } from "ely/saas";
import { sample } from "../samples/saas";

/** 1151 IncidentBanner: an outage in progress, across the top: what is affected, a lamp, how long ago it began, a key to the status page and a key to hide it. */
export function Demo() {
  return (
    <View class="gap-6">
      <IncidentBanner message={sample.incident_message} since={Date.now() - 1800000} />
      <IncidentBanner message={sample.incident_message} since={Date.now() - 7200000} variant="warning" />
    </View>
  );
}
