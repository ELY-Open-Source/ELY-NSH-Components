import { View } from "nsh";
import { ProctoringStatus } from "ely/education";
import { sample } from "../samples/education";

/** 0980 ProctoringStatus: what a remotely watched test can see: the webcam view, lamps for camera, microphone, screen share and identity check, the connection strength, and a key to call for help. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProctoringStatus src={sample.camera} checks={[0, 1, 2, 3]} signal={4} />
      <ProctoringStatus src={sample.camera} checks={[0, 2]} signal={1} variant="signal" />
    </View>
  );
}
