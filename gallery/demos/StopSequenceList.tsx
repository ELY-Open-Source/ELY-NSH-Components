import { View } from "nsh";
import { StopSequenceList } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0780 StopSequenceList: the order of the day's stops, each a slot moved up or down or removed, with the next stop named above. */
export function Demo() {
  return (
    <View class="gap-6">
      <StopSequenceList stops={sample.stop_addresses} />
      <StopSequenceList stops={sample.stop_addresses} variant="rows" />
    </View>
  );
}
