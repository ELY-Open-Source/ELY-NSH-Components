import { View } from "nsh";
import { GeofenceEditor } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0777 GeofenceEditor: drawing a geofence: its centre placed on a pad, its radius on a slider, a name, and which crossings raise an alert, saved with a key. */
export function Demo() {
  return (
    <View class="gap-6">
      <GeofenceEditor name={sample.fence} />
      <GeofenceEditor name="" variant="scope" />
    </View>
  );
}
