import { View } from "nsh";
import { ConstructionSites } from "ely/gov";
import { sample } from "../samples/gov";

/** 2449 ConstructionSites: the city's building sites: their schedules on a chart with today marked, and the open site notices. */
export function Demo() {
  return (
    <View class="gap-6">
      <ConstructionSites sites={sample.building_sites} starts={[1, 12, 30, 45]} durations={[120, 60, 90, 40]} today={52} notices={sample.site_notices} places={sample.notice_places} />
      <ConstructionSites sites={sample.building_sites} starts={[1, 12, 30, 45]} durations={[120, 60, 90, 40]} today={52} notices={sample.site_notices} places={sample.notice_places} variant="ruled" />
    </View>
  );
}
