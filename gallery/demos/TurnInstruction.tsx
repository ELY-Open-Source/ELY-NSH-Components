import { View } from "nsh";
import { TurnInstruction } from "ely/car";
import { sample } from "../samples/car";

/** 1638 TurnInstruction: the next manoeuvre as a card: its arrow, what to do, the street, and the distance to it. */
export function Demo() {
  return (
    <View class="gap-6">
      <TurnInstruction turn={2} action={sample.turn_action} street={sample.turn_street} distance="300 m" />
      <TurnInstruction turn={0} action={sample.turn_ahead} street={sample.turn_street} distance="2 km" variant="ink" />
    </View>
  );
}
