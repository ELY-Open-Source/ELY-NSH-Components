import { View } from "nsh";
import { GridManagerList } from "ely/gov";
import { sample } from "../samples/gov";

/** 2439 GridManagerList: the grid managers: who is on duty as a row of avatars, and every manager with their grid, state and open cases in a table. */
export function Demo() {
  return (
    <View class="gap-6">
      <GridManagerList names={sample.managers} grids={sample.grids} states={[0, 1, 0, 2, 1]} cases={[2, 4, 0, 0, 3]} />
      <GridManagerList names={sample.managers} grids={sample.grids} states={[0, 1, 0, 2, 1]} cases={[2, 4, 0, 0, 3]} variant="striped" />
    </View>
  );
}
