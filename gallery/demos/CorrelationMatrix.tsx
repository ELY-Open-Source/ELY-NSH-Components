import { View } from "nsh";
import { CorrelationMatrix } from "ely/finance";
import { sample } from "../samples/finance";

/** 0432 CorrelationMatrix: pairwise correlations as a shaded matrix with its scale; a press on a cell names the pair. */
export function Demo() {
  return (
    <View class="gap-6">
      <CorrelationMatrix assets={sample.assets} values={[[1, -0.32, 0.12, 0.78, 0.05], [-0.32, 1, 0.41, -0.18, 0.22], [0.12, 0.41, 1, 0.09, 0.6], [0.78, -0.18, 0.09, 1, 0.02], [0.05, 0.22, 0.6, 0.02, 1]]} />
      <CorrelationMatrix assets={sample.assets} values={[[1, -0.32, 0.12, 0.78, 0.05], [-0.32, 1, 0.41, -0.18, 0.22], [0.12, 0.41, 1, 0.09, 0.6], [0.78, -0.18, 0.09, 1, 0.02], [0.05, 0.22, 0.6, 0.02, 1]]} variant="dots" />
    </View>
  );
}
