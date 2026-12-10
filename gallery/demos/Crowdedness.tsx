import { View } from "nsh";
import { Crowdedness } from "ely/travel";
import { sample } from "../samples/travel";

/** 1759 Crowdedness: how full each carriage is as bars along the train, with the quietest carriage named under them. */
export function Demo() {
  return (
    <View class="gap-6">
      <Crowdedness carriages={sample.carriages} values={sample.carriage_load} />
      <Crowdedness carriages={sample.carriages} values={sample.carriage_load} variant="histogram" />
    </View>
  );
}
