import { View } from "nsh";
import { AccessRequestQueue } from "ely/saas";
import { sample } from "../samples/saas";

/** 1091 AccessRequestQueue: requests for access waiting for an answer: who asked for what and why, the chosen request spelled out, a role to grant, and keys to approve or deny. */
export function Demo() {
  return (
    <View class="gap-6">
      <AccessRequestQueue people={sample.people} resources={sample.request_resources} reasons={sample.request_reasons} times={sample.activity_times} />
      <AccessRequestQueue people={sample.people} resources={sample.request_resources} reasons={sample.request_reasons} times={sample.activity_times} variant="dense" />
    </View>
  );
}
