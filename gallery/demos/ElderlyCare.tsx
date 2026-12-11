import { View } from "nsh";
import { ElderlyCare } from "ely/gov";
import { sample } from "../samples/gov";

/** 2516 ElderlyCare: asking for elderly care: the service, a day on the calendar, the hotline, and a request key. */
export function Demo() {
  return (
    <View class="gap-6">
      <ElderlyCare services={sample.care_services} hints={sample.care_hints} costs={sample.care_costs} />
      <ElderlyCare services={sample.care_services} hints={sample.care_hints} costs={sample.care_costs} variant="card" />
    </View>
  );
}
