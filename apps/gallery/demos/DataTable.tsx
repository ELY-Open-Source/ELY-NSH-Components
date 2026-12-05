import { signal, View } from "nsh";
import { DataTable } from "ely-nsh";

const ROWS = 100_000;
const PAGE = 400;
const columns = [
  { key: "id", title: "ID", width: 88, align: "end" as const },
  { key: "symbol", title: "SYMBOL", width: 96 },
  { key: "price", title: "PRICE", width: 104, align: "end" as const },
  { key: "change", title: "CHANGE", width: 96, align: "end" as const },
  { key: "volume", title: "VOLUME", width: 120, align: "end" as const },
];

function row(i: number) {
  return {
    id: i,
    symbol: `S${(i % 46655).toString(36).toUpperCase().padStart(3, "0")}`,
    price: (100 + ((i * 7919) % 10000) / 100).toFixed(2),
    change: ((((i * 104729) % 2001) - 1000) / 100).toFixed(2),
    volume: (i * 2654435761) % 1000000,
  };
}

function page(start: number) {
  const end = Math.min(ROWS, start + PAGE);
  return { start, rows: Array.from({ length: end - start }, (_, k) => row(start + k)) };
}

export default function Market() {
  const held = signal(page(0));
  return (
    <View class="h-96 w-[506px] max-w-full">
      <DataTable
        label="MARKET DATA"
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
