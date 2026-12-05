import { signal, View } from "nsh";
import { VirtualList } from "ely-nsh";

const ROWS = 100_000;
const PAGE = 400;

function page(start: number) {
  const end = Math.min(ROWS, start + PAGE);
  return { start, items: Array.from({ length: end - start }, (_, k) => ({ title: `Sample ${String(start + k + 1).padStart(5, "0")}`, value: `${((start + k) * 37) % 1000} ms` })) };
}

export default function VirtualListDemo() {
  const held = signal(page(0));
  return (
    <View class="h-96 w-[320px] max-w-full">
      <VirtualList
        label="Samples"
        items={held().items}
        dataStart={held().start}
        rowCount={ROWS}
        onVisibleRowsChange={({ range: { start, end } }) => {
          const now = held();
          if (start < now.start || end > now.start + now.items.length) held.set(page(Math.max(0, start - PAGE / 4)));
        }}
      />
    </View>
  );
}
