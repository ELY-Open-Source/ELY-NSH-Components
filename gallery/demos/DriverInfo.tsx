import { View } from "nsh";
import { DriverInfo } from "ely/travel";
import { sample } from "../samples/travel";

/** 1736 DriverInfo: who is driving: the photo, a line about them, their rating, trips and years, and keys to message or call. */
export function Demo() {
  return (
    <View class="gap-6">
      <DriverInfo name={sample.driver_name} bio={sample.driver_bio} src={sample.driver_photo} values={sample.driver_values} languages={sample.driver_languages} />
      <DriverInfo name={sample.driver_name} bio={sample.driver_bio} src={sample.driver_photo} values={sample.driver_values} languages={sample.driver_languages} variant="hover" />
    </View>
  );
}
