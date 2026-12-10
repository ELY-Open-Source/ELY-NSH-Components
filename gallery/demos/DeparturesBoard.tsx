import { View } from "nsh";
import { DeparturesBoard } from "ely/travel";
import { sample } from "../samples/travel";

/** 1749 DeparturesBoard: a station's departure board: the next departures scrolling on a dot matrix over a table of line, destination, due time and platform. */
export function Demo() {
  return (
    <View class="gap-6">
      <DeparturesBoard station={sample.station} rows={sample.departures} />
      <DeparturesBoard station={sample.station} rows={sample.departures} variant="paper" />
    </View>
  );
}
