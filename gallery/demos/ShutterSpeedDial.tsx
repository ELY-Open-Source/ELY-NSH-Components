import { View } from "nsh";
import { ShutterSpeedDial } from "ely/video";
import { sample } from "../samples/video";

/** 1448 ShutterSpeedDial: the shutter speed on a wheel, with the same speed as a shutter angle for the frame rate. */
export function Demo() {
  return (
    <View class="gap-6">
      <ShutterSpeedDial speeds={sample.shutter_speeds} value={2} fps={24} />
      <ShutterSpeedDial speeds={sample.shutter_speeds} value={4} fps={25} variant="flat" />
    </View>
  );
}
