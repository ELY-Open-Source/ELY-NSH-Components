import { signal, View } from "nsh";
import { VirtualTable } from "ely-nsh";

const ROWS = 100_000;
const PAGE = 400;
const columns = [
  { key: "take", title: "Take", width: 96, align: "end" as const },
  { key: "length", title: "Length", width: 96, align: "end" as const },
  { key: "peak", title: "Peak", width: 96, align: "end" as const },
];

function row(i: number) {
  return {
    take: String(i + 1).padStart(6, "0"),
    length: `${Math.floor((i * 7919) % 600 / 60)}:${String((i * 7919) % 60).padStart(2, "0")}`,
    peak: (-((i * 104729) % 240) / 10).toFixed(1),
  };
}

function page(start: number) {
  const end = Math.min(ROWS, start + PAGE);
  return { start, rows: Array.from({ length: end - start }, (_, k) => row(start + k)) };
}

export default function VirtualTableDemo() {
  const held = signal(page(0));
  return (
    <View class="h-96 w-[320px] max-w-full">
      <VirtualTable
        label="Take log"
        columns={columns}
        data={held().rows}
        dataStart={held().start}
        rowCount={ROWS}
        onVisibleRowsChange={({ range: { start, end } }) => {
          const now = held();
          if (start < now.start || end > now.start + now.rows.length) held.set(page(Math.max(0, start - PAGE / 4)));
        }}
      />
    </View>
  );
}
