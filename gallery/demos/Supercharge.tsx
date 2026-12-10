import { View } from "nsh";
import { Supercharge } from "ely/car";
import { sample } from "../samples/car";

/** 1707 Supercharge: a fast charge in progress: a ring of the charge, the power now in big digits, and the energy and cost so far. */
export function Demo() {
  return (
    <View class="gap-6">
      <Supercharge charge={46} power="212" figures={sample.supercharge_figures} />
      <Supercharge charge={78} power="96" figures={sample.supercharge_figures} variant="segments" />
    </View>
  );
}
