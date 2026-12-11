import { View } from "nsh";
import { ServiceRequest } from "ely/energy";
import { sample } from "../samples/energy";

/** 2388 ServiceRequest: service requests: open and closed requests with counts, where the chosen request stands, and a key to start a new one. */
export function Demo() {
  return (
    <View class="gap-6">
      <ServiceRequest counts={["2", "14"]} steps={sample.request_steps} times={sample.request_times} current={2} />
      <ServiceRequest counts={["0", "16"]} steps={sample.request_steps} times={sample.request_times} current={3} variant="ledger" />
    </View>
  );
}
