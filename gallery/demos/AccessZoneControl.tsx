import { View } from "nsh";
import { AccessZoneControl } from "ely/industry";
import { sample } from "../samples/industry";

/** 2278 AccessZoneControl: access to restricted zones: each zone with who is inside, the chosen zone's door lock to switch, and whether it is locked now. */
export function Demo() {
  return (
    <View class="gap-6">
      <AccessZoneControl zones={sample.access_zones} occupancy={sample.zone_occupancy} locked={[0, 3]} />
      <AccessZoneControl zones={sample.access_zones} occupancy={sample.zone_occupancy} locked={[]} variant="dot" />
    </View>
  );
}
