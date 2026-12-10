import { View } from "nsh";
import { MaintenanceSchedule } from "ely/car";
import { sample } from "../samples/car";

/** 1717 MaintenanceSchedule: the service plan as a path: each service with what it covers and when it falls due, the next one marked. */
export function Demo() {
  return (
    <View class="gap-6">
      <MaintenanceSchedule services={sample.services} due={sample.service_due} next={1} />
      <MaintenanceSchedule services={sample.services} due={sample.service_due} next={2} variant="row" />
    </View>
  );
}
