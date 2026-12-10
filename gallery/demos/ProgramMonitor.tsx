import { View } from "nsh";
import { ProgramMonitor } from "ely/video";
import { sample } from "../samples/video";

/** 1400 ProgramMonitor: the edit as it plays: the picture, the transport keys, the timecode, and the view size. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProgramMonitor src={sample.clip_src} name="Main edit" at={61} playing />
      <ProgramMonitor src={sample.clip_src} name="Teaser" at={12} variant="strip" />
    </View>
  );
}
