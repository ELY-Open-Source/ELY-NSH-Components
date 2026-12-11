import { View } from "nsh";
import { CompressorStation } from "ely/energy";
import { sample } from "../samples/energy";

/** 2403 CompressorStation: a compressor station: suction and discharge pressure and throughput, and a lever for each unit to run, hold or stop it. */
export function Demo() {
  return (
    <View class="gap-6">
      <CompressorStation readings={sample.compressor_readings} units={sample.compressors} states={[0, 0, 1, 2]} />
      <CompressorStation readings={sample.compressor_readings} units={sample.compressors} states={[0, 1, 1, 0]} variant="rocker" />
    </View>
  );
}
