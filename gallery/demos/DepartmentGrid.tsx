import { View } from "nsh";
import { DepartmentGrid } from "ely/medical";
import { sample } from "../samples/medical";

/** 0838 DepartmentGrid: a hospital's departments as a grid of tiles with where each is, a filter field that narrows the tiles, and a tile opening its department. */
export function Demo() {
  return (
    <View class="gap-6">
      <DepartmentGrid departments={sample.departments} places={sample.department_places} />
      <DepartmentGrid departments={sample.departments} places={sample.department_places} variant="masonry" />
    </View>
  );
}
