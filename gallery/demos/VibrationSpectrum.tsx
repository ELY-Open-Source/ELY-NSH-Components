import { View } from "nsh";
import { VibrationSpectrum } from "ely/industry";
import { sample } from "../samples/industry";

/** 2211 VibrationSpectrum: a machine's vibration spectrum: the overall level against its alarm limit, a lamp past it, and the amplitude by frequency band to freeze. */
export function Demo() {
  return (
    <View class="gap-6">
      <VibrationSpectrum name="M-7 Drive end" values={[0.32, 0.86, 0.41, 0.22, 0.18, 0.12, 0.09, 0.06]} bands={sample.vib_bands} overall={4.8} limit={7.1} />
      <VibrationSpectrum name="M-9 Fan end" values={[0.12, 0.21, 0.92, 0.38, 0.26, 0.2, 0.14, 0.1]} bands={sample.vib_bands} overall={7.6} limit={7.1} variant="outline" />
    </View>
  );
}
