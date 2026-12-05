import { View } from "nsh";
import { PivotTable } from "ely-nsh";

const instruments = ["Drums", "Bass", "Synth", "Vocals"];
const days = ["Mon", "Tue", "Wed"];
const records = instruments.flatMap((row, r) => days.map((column, c) => ({ row, column, value: ((r + 2) * (c + 3) * 7) % 50 + 10 })));

export default function PivotTableDemo() {
  return (
    <View class="h-72 w-[400px] max-w-full">
      <PivotTable label="Recorded minutes" rowTitle="Instrument" records={records} />
    </View>
  );
}
