import { View } from "nsh";
import { ScanToVerify } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0731 ScanToVerify: checking items by scanning them: the camera in scan mode, a lamp lit when the last code was expected, the count against what is due and the codes read so far. */
export function Demo() {
  return (
    <View class="gap-6">
      <ScanToVerify src={sample.camera} expected={sample.eans} scanned={sample.eans.slice(0, 2)} />
      <ScanToVerify src={sample.camera} expected={sample.eans} scanned={sample.wrong_scan} variant="ink" />
    </View>
  );
}
