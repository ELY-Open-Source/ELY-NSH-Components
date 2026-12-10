import { View } from "nsh";
import { GridOverlay } from "ely/video";
import { sample } from "../samples/video";

/** 1453 GridOverlay: guides over the frame: the grid to draw, and chips for a center cross and a horizon line. */
export function Demo() {
  return (
    <View class="gap-6">
      <GridOverlay grids={sample.grids} grid={1} />
      <GridOverlay grids={sample.grids} grid={3} variant="quiet" />
    </View>
  );
}
