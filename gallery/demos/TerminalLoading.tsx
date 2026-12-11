import { View } from "nsh";
import { TerminalLoading } from "ely/energy";
import { sample } from "../samples/energy";

/** 2406 TerminalLoading: the loading rack: each bay's trucks booked by hour on a chart, and a key to call the next truck. */
export function Demo() {
  return (
    <View class="gap-6">
      <TerminalLoading trucks={sample.trucks} starts={[1, 1, 2, 3, 3, 5]} hours={[1, 2, 1, 2, 1, 1]} now={3} />
      <TerminalLoading trucks={sample.trucks} starts={[1, 1, 2, 3, 3, 5]} hours={[1, 2, 1, 2, 1, 1]} now={4} variant="ruled" />
    </View>
  );
}
