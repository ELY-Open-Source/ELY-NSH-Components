import { View } from "nsh";
import { LocationSharingSettings } from "ely/social";
import { sample } from "../samples/social";

/** 1952 LocationSharingSettings: when the app may know where you are, whether it is exact, and the people you share a live location with until a set time, each with a stop key. */
export function Demo() {
  return (
    <View class="gap-6">
      <LocationSharingSettings mode={1} people={sample.people} until={sample.share_until} />
      <LocationSharingSettings mode={0} people={[]} until={[]} variant="card" />
    </View>
  );
}
