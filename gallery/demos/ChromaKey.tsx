import { View } from "nsh";
import { ChromaKey } from "ely/video";
import { sample } from "../samples/video";

/** 1416 ChromaKey: the green screen key: the key color, knobs for tolerance, softness and spill, and the picture against its matte. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChromaKey color="#2bd14b" values={[0.42, 0.18, 0.6]} src={sample.still} matte={sample.matte} />
      <ChromaKey color="#2b5bd1" values={[0.3, 0.3, 0.4]} src={sample.still} matte={sample.matte} variant="inverse" />
    </View>
  );
}
