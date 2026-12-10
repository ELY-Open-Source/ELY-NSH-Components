import { View } from "nsh";
import { MarkerRuler } from "ely/audio";
import { sample } from "../samples/audio";

/** 1278 MarkerRuler: named markers on the song's time ruler: the ruler with a tick per marker, the marker list, and a key to drop a marker at the playhead. */
export function Demo() {
  return (
    <View class="gap-6">
      <MarkerRuler names={sample.marker_names} times={sample.marker_times} duration={210} at={40} />
      <MarkerRuler names={sample.marker_names} times={sample.marker_times} duration={210} variant="rail" />
    </View>
  );
}
