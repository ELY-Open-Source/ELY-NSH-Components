import { View } from "nsh";
import { OtaUpdate } from "ely/car";
import { sample } from "../samples/car";

/** 1719 OtaUpdate: a software update for the car: the version, size and install time, what is new, the download, and a key held to install. */
export function Demo() {
  return (
    <View class="gap-6">
      <OtaUpdate details={sample.ota_details} notes={sample.ota_notes} downloaded={100} />
      <OtaUpdate details={sample.ota_details} notes={sample.ota_notes} downloaded={45} variant="scan" />
    </View>
  );
}
