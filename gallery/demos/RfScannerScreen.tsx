import { View } from "nsh";
import { RfScannerScreen } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0739 RfScannerScreen: a handheld scanner's screen: signal and battery up top, the prompt on a lit two-line display, a field the code is scanned into and the function keys below. */
export function Demo() {
  return (
    <View class="gap-6">
      <RfScannerScreen lines={sample.rf_lines} signal={3} battery={0.62} />
      <RfScannerScreen lines={sample.rf_lines} signal={1} battery={0.18} charging={true} variant="reflective" />
    </View>
  );
}
