import { View } from "nsh";
import { ClassRoster } from "ely/education";
import { sample } from "../samples/education";

/** 0989 ClassRoster: the students in a class: the class and its size, a search by name or number, a table of each student with number, guardian and average, and a key to add one. */
export function Demo() {
  return (
    <View class="gap-6">
      <ClassRoster class={sample.class_title} rows={sample.roster_rows} />
      <ClassRoster class={sample.class_title} rows={sample.roster_rows} variant="ledger" />
    </View>
  );
}
