import { View } from "nsh";
import { PublicCameraRequest } from "ely/gov";
import { sample } from "../samples/gov";

/** 2507 PublicCameraRequest: requesting public camera footage: the camera, the day, the time window, the case number and the reason, and a send key. */
export function Demo() {
  return (
    <View class="gap-6">
      <PublicCameraRequest cameras={sample.cameras} />
      <PublicCameraRequest cameras={sample.cameras} variant="bare" />
    </View>
  );
}
