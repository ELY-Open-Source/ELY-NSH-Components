import { View } from "nsh";
import { RemoteMonitoringPanel } from "ely/medical";
import { sample } from "../samples/medical";

/** 0926 RemoteMonitoringPanel: a clinician's view of patients monitored at home: a count per status, the patients with status lamps, and each one's latest heart rate, blood pressure, oxygen and glucose, narrowed to those that need attention. */
export function Demo() {
  return (
    <View class="gap-6">
      <RemoteMonitoringPanel patients={sample.rpm_patients} statuses={[0, 2, 1, 0, 0]} latest={sample.rpm_latest} />
      <RemoteMonitoringPanel patients={sample.rpm_patients} statuses={[0, 2, 1, 0, 0]} latest={sample.rpm_latest} variant="roster" />
    </View>
  );
}
