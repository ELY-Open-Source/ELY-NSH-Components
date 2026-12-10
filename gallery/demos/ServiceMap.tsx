import { View } from "nsh";
import { ServiceMap } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1203 ServiceMap: how services call each other: the calls as flows between services, and the services listed with their error rates. */
export function Demo() {
  return (
    <View class="gap-6">
      <ServiceMap services={sample.services} calls={sample.service_calls} errors={sample.service_errors} />
      <ServiceMap services={sample.services} calls={sample.service_calls} errors={sample.service_errors} variant="ruled" />
    </View>
  );
}
