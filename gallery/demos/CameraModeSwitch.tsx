import { View } from "nsh";
import { CameraModeSwitch } from "ely/video";
import { sample } from "../samples/video";

/** 1459 CameraModeSwitch: the camera mode on a knob to turn and push: photo, video, slow motion, time-lapse and portrait. */
export function Demo() {
  return (
    <View class="gap-6">
      <CameraModeSwitch modes={sample.camera_modes} value={1} />
      <CameraModeSwitch modes={sample.camera_modes} value={3} variant="panel" />
    </View>
  );
}
