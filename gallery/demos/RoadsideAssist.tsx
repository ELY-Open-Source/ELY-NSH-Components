import { View } from "nsh";
import { RoadsideAssist } from "ely/car";
import { sample } from "../samples/car";

/** 1724 RoadsideAssist: help at the roadside: what went wrong, where the car is, and a key held to call for help. */
export function Demo() {
  return (
    <View class="gap-6">
      <RoadsideAssist location={sample.roadside_place} value={0} />
      <RoadsideAssist location={sample.roadside_place} value={2} variant="card" />
    </View>
  );
}
