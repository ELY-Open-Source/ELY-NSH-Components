import { View } from "nsh";
import { ChildcareFinder } from "ely/gov";
import { sample } from "../samples/gov";

/** 2517 ChildcareFinder: finding childcare: filters for age, hours and fees, and the centres that match with their places free. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChildcareFinder centres={sample.centres} lines={sample.centre_lines} />
      <ChildcareFinder centres={sample.centres} lines={sample.centre_lines} variant="rail" />
    </View>
  );
}
