import { signal, Text, View } from "nsh";
import { DataTable } from "ely/ui";
import { copy, fill } from "../copy";
import { Section } from "../section";

const ROWS = 100_000;
const SYMBOLS = ["AAPL", "MSFT", "NVDA", "TSLA", "AMZN", "META", "GOOG", "0700.HK"];
const columns = [copy.table.id, copy.table.symbol, copy.table.side, copy.table.qty, copy.table.price];

/** Deterministic rows, so every target shows the same table. */
const rows = Array.from({ length: ROWS }, (_, i) => [
  `#${String(i).padStart(6, "0")}`,
  SYMBOLS[i % SYMBOLS.length],
  i % 3 === 0 ? copy.table.sell : copy.table.buy,
  String(((i * 37) % 900) + 100),
  (((i * 7919) % 50000) / 100 + 10).toFixed(2),
]);

/** 0141 DataTable: 100,000 rows; press a header to sort, a row to select. */
export function Demo() {
  const selected = signal("");
  return (
    <View class="gap-6">
      <Section title={fill(copy.table.count, { n: ROWS.toLocaleString("en-US") })}>
        <View class="gap-2">
          <DataTable label={copy.table.label} columns={columns} rows={rows} onSelect={({ value }) => selected.set(rows[value][0])} />
          <Text class="font-mono text-xs text-foreground">{fill(copy.table.selected, { id: selected() })}</Text>
        </View>
      </Section>
      <Section title={copy.sections.variants}>
        <DataTable label={copy.table.label} columns={columns} rows={rows.slice(0, 8)} variant="striped" size="small" />
      </Section>
    </View>
  );
}
