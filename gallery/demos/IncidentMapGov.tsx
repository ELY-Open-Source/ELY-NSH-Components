import { View } from "nsh";
import { IncidentMapGov } from "ely/gov";
import { sample } from "../samples/gov";

/** 2452 IncidentMapGov: the incident map: incidents plotted by kind with a legend to read them, and every incident with its place, time and level in a table. */
export function Demo() {
  return (
    <View class="gap-6">
      <IncidentMapGov kinds={sample.incident_kinds} points={sample.incident_points} rows={sample.incident_rows} />
      <IncidentMapGov kinds={sample.incident_kinds} points={sample.incident_points} rows={sample.incident_rows} variant="bubble" />
    </View>
  );
}
