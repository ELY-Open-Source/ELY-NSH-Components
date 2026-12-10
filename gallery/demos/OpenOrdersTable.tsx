import { signal, Text, View } from "nsh";
import { OpenOrdersTable, type Order } from "ely/finance";
import { copy, fill } from "../copy";
import { Section } from "../section";

const SYMBOLS = ["AAPL", "NVDA", "TSLA", "0700.HK"];
const STATUSES = ["open", "partial", "filled", "cancelled"] as const;

/** Deterministic orders: working ones first, then done ones. */
function orders(done: boolean): Order[] {
  return Array.from({ length: 40 }, (_, i) => ({
    id: `O${String(i + (done ? 500 : 100))}`,
    symbol: SYMBOLS[i % SYMBOLS.length],
    side: i % 2 === 0 ? "buy" : "sell",
    qty: ((i * 13) % 20) * 10 + 10,
    price: ((i * 977) % 30000) / 100 + 50,
    status: STATUSES[(i % 2) + (done ? 2 : 0)],
    time: `09:${String(30 + (i % 30)).padStart(2, "0")}:${String((i * 7) % 60).padStart(2, "0")}`,
  }));
}

/** 0386 OpenOrdersTable and 0387 OrderHistoryTable, its `history` variant. */
export function Demo() {
  const selected = signal("");
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <OpenOrdersTable orders={orders(false)} onSelect={({ id }) => selected.set(id)} />
          <OpenOrdersTable orders={orders(true)} variant="history" size="small" onSelect={({ id }) => selected.set(id)} />
          <Text class="font-mono text-xs text-foreground">{fill(copy.table.selected, { id: selected() })}</Text>
        </View>
      </Section>
    </View>
  );
}
