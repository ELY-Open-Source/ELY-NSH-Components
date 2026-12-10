import { View } from "nsh";
import { TravelerDetails } from "ely/travel";
import { sample } from "../samples/travel";

/** 1803 TravelerDetails: a traveller's details as on the passport: names, date of birth and passport number, a summary of what to fix, and a key to save. */
export function Demo() {
  return (
    <View class="gap-6">
      <TravelerDetails value={sample.traveller} birth={sample.traveller_birth} />
      <TravelerDetails value={sample.traveller} birth={sample.traveller_birth} invalid variant="bare" />
    </View>
  );
}
