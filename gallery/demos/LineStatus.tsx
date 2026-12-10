import { View } from "nsh";
import { LineStatus } from "ely/travel";
import { sample } from "../samples/travel";

/** 1750 LineStatus: how each line is running: a lamp and state word per line in a grid, when it was checked, and a link to the full report. */
export function Demo() {
  return (
    <View class="gap-6">
      <LineStatus lines={sample.status_lines} states={sample.status_states} updated={sample.status_updated} />
      <LineStatus lines={sample.status_lines} states={sample.status_states} updated={sample.status_updated} variant="inset" />
    </View>
  );
}
