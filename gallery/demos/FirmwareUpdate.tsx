import { View } from "nsh";
import { FirmwareUpdate } from "ely/home";
import { sample } from "../samples/home";

/** 1601 FirmwareUpdate: a firmware update: the version now and the new one, the release notes folded to a few lines, the install progress, and a key to install. */
export function Demo() {
  return (
    <View class="gap-6">
      <FirmwareUpdate versions="1.4.2 → 1.5.0" notes={sample.release_notes} progress={0} />
      <FirmwareUpdate versions="2.0.1 → 2.1.0" notes={sample.release_notes} progress={64} variant="scan" />
    </View>
  );
}
