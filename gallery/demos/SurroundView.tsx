import { View } from "nsh";
import { SurroundView } from "ely/car";
import { sample } from "../samples/car";

/** 1689 SurroundView: the cameras round the car: the view chosen from above, front, rear or the sides, and lamps for each side where something is close. */
export function Demo() {
  return (
    <View class="gap-6">
      <SurroundView src={sample.video} view={0} near={[1]} />
      <SurroundView src={sample.video} view={2} near={[]} variant="bare" />
    </View>
  );
}
