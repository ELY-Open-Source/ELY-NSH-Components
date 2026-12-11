import { View } from "nsh";
import { PmuWaveform } from "ely/energy";
import { sample } from "../samples/energy";

/** 2313 PmuWaveform: a phasor measurement unit: the waveform it samples on a scope, and its magnitude, angle, frequency and rate of change in a backlit window. */
export function Demo() {
  return (
    <View class="gap-6">
      <PmuWaveform samples={sample.sine} rate={1} readings={sample.pmu_readings} />
      <PmuWaveform samples={sample.sine} rate={0} readings={sample.pmu_readings} variant="outline" />
    </View>
  );
}
