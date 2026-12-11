import { View } from "nsh";
import { OfficeLocator } from "ely/gov";
import { sample } from "../samples/gov";

/** 2429 OfficeLocator: finding a service hall: the halls plotted on a map grid, the halls in a list, and the chosen hall's address and hours with a directions key. */
export function Demo() {
  return (
    <View class="gap-6">
      <OfficeLocator offices={sample.offices} points={sample.office_points} addresses={sample.office_addresses} hours={sample.office_hours} />
      <OfficeLocator offices={sample.offices} points={sample.office_points} addresses={sample.office_addresses} hours={sample.office_hours} variant="bubble" />
    </View>
  );
}
