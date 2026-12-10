import { View } from "nsh";
import { CompressedAir } from "ely/industry";
import { sample } from "../samples/industry";

/** 2281 CompressedAir: the compressed air system: header pressure on a dial, each compressor running or idle with its load, and the leak loss estimated. */
export function Demo() {
  return (
    <View class="gap-6">
      <CompressedAir pressure={6.8} compressors={sample.compressors} loads={[82, 64, 0]} leak={sample.air_leak} />
      <CompressedAir pressure={5.9} compressors={sample.compressors} loads={[100, 100, 74]} leak={sample.air_leak} variant="ink" />
    </View>
  );
}
