import { View } from "nsh";
import { MaintenanceNotice } from "ely/saas";
import { sample } from "../samples/saas";

/** 1152 MaintenanceNotice: planned downtime ahead: what will happen and when, the time left before it starts, the parts affected as tags, and a key to be told when it is over. */
export function Demo() {
  return (
    <View class="gap-6">
      <MaintenanceNotice title={sample.maintenance_title} starts={Date.now() + 129600000} window={sample.maintenance_window} parts={sample.status_parts} />
      <MaintenanceNotice title={sample.maintenance_title} starts={Date.now() + 5400000} window={sample.maintenance_window} parts={sample.status_parts} variant="inline" />
    </View>
  );
}
