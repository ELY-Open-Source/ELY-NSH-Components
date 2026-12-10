import { View } from "nsh";
import { Viewfinder } from "ely/video";
import { sample } from "../samples/video";

/** 1444 Viewfinder: the camera's viewfinder: the live picture with shutter, switch and flash keys, and the settings in a bar under it. */
export function Demo() {
  return (
    <View class="gap-6">
      <Viewfinder src="" settings={sample.camera_settings} flash={2} />
      <Viewfinder src="" settings={sample.camera_settings} flash={0} variant="scan" />
    </View>
  );
}
