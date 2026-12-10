import { View } from "nsh";
import { BoardingPass } from "ely/travel";
import { sample } from "../samples/travel";

/** 1791 BoardingPass: the boarding pass: the passenger, the flight, gate, seat and boarding time in cells, and the code to scan at the gate. */
export function Demo() {
  return (
    <View class="gap-6">
      <BoardingPass passenger={sample.passenger} details={sample.pass_details} code={sample.boarding_code} />
      <BoardingPass passenger={sample.passenger} details={sample.pass_details} code={sample.boarding_code} variant="accent" />
    </View>
  );
}
