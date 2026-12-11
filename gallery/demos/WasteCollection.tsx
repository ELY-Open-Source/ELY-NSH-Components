import { View } from "nsh";
import { WasteCollection } from "ely/gov";
import { sample } from "../samples/gov";

/** 2509 WasteCollection: bin collection at home: the time to the next pickup, the next date for each bin, and a switch for reminders. */
export function Demo() {
  return (
    <View class="gap-6">
      <WasteCollection next={1765440000000} bins={sample.bins} dates={sample.bin_dates} alerts={false} />
      <WasteCollection next={1765440000000} bins={sample.bins} dates={sample.bin_dates} alerts={true} variant="inline" />
    </View>
  );
}
