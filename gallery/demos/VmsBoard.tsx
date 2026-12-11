import { View } from "nsh";
import { VmsBoard } from "ely/gov";
import { sample } from "../samples/gov";

/** 2475 VmsBoard: a roadside message sign: the sign to set, the preset messages to pick from, a dot matrix preview, and a key to publish. */
export function Demo() {
  return (
    <View class="gap-6">
      <VmsBoard signs={sample.signs} messages={["ACCIDENT AHEAD - USE EXIT 4", "ROADWORKS 2 KM", "SLOW DOWN - FOG", "EVENT TRAFFIC 18:00-23:00"]} />
      <VmsBoard signs={sample.signs} messages={["ACCIDENT AHEAD - USE EXIT 4", "ROADWORKS 2 KM", "SLOW DOWN - FOG", "EVENT TRAFFIC 18:00-23:00"]} variant="paper" />
    </View>
  );
}
