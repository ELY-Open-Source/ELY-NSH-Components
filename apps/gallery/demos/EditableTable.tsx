import { signal, View } from "nsh";
import { EditableTable } from "ely-nsh";

const columns = [
  { key: "channel", title: "Channel", width: 128 },
  { key: "gain", title: "Gain", width: 96, align: "end" as const },
  { key: "pan", title: "Pan", width: 96, align: "end" as const },
];

export default function EditableTableDemo() {
  const rows = signal(["Kick", "Snare", "Bass", "Lead"].map((channel, i) => ({ channel, gain: (-6 + i * 1.5).toFixed(1), pan: ["C", "L12", "C", "R20"][i] })));
  return (
    <View class="h-64 w-[320px] max-w-full">
      <EditableTable
        label="Mixer"
        columns={columns}
        data={rows()}
        onCellChange={({ row, key, value }) => rows.set(rows().map((r, i) => (i === row ? { ...r, [key]: value } : r)))}
      />
    </View>
  );
}
