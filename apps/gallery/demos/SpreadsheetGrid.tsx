import { signal, View } from "nsh";
import { SpreadsheetGrid } from "ely-nsh";

const columns = [
  { key: "track", title: "Track", width: 120 },
  { key: "gain", title: "Gain", width: 96, align: "end" as const },
  { key: "pan", title: "Pan", width: 96, align: "end" as const },
  { key: "mute", title: "Mute", width: 96, align: "end" as const },
];

export default function SpreadsheetGridDemo() {
  const rows = signal([
    { track: "Kick", gain: "-6.0", pan: "0", mute: "0" },
    { track: "Snare", gain: "-9.5", pan: "-12", mute: "0" },
    { track: "Bass", gain: "-4.0", pan: "0", mute: "0" },
    { track: "Lead", gain: "-11.0", pan: "24", mute: "1" },
    { track: "Vocal", gain: "-3.5", pan: "0", mute: "0" },
  ]);
  return (
    <View class="h-80 w-[460px] max-w-full">
      <SpreadsheetGrid
        label="Mix sheet"
        columns={columns}
        data={rows()}
        onCellChange={({ row, key, value }) => rows.set(rows().map((r, i) => (i === row ? { ...r, [key]: value } : r)))}
      />
    </View>
  );
}
