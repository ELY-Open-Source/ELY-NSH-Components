import { View } from "nsh";
import { GridSnapControl } from "ely/audio";
import { sample } from "../samples/audio";

/** 1283 GridSnapControl: how edits snap to the grid: a stepped knob for the grid size, straight or triplet feel, and a switch to snap at all. */
export function Demo() {
  return (
    <View class="gap-6">
      <GridSnapControl grids={sample.grid_sizes} grid={2} checked />
      <GridSnapControl grids={sample.grid_sizes} grid={1} variant="inverse" />
    </View>
  );
}
