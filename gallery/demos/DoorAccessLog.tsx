import { View } from "nsh";
import { DoorAccessLog } from "ely/home";
import { sample } from "../samples/home";

/** 1557 DoorAccessLog: who came and went through a door: each entry with how they got in and when, filtered by kind, with earlier entries on request. */
export function Demo() {
  return (
    <View class="gap-6">
      <DoorAccessLog door="Front door" people={sample.access_people} actions={sample.access_actions} kinds={sample.access_kinds} times={sample.access_times} />
      <DoorAccessLog door="Garage" people={sample.access_people} actions={sample.access_actions} kinds={sample.access_kinds} times={sample.access_times} variant="lines" />
    </View>
  );
}
