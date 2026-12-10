import { View } from "nsh";
import { ShareLocation } from "ely/travel";
import { sample } from "../samples/travel";

/** 1823 ShareLocation: sharing where the user is: a code to scan, how long to share for, a key to copy the link, and when sharing stops. */
export function Demo() {
  return (
    <View class="gap-6">
      <ShareLocation link={sample.location_link} until={sample.location_until} />
      <ShareLocation link={sample.location_link} until={sample.location_until} value={1} variant="accent" />
    </View>
  );
}
