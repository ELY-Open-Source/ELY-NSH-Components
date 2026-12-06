import { signal, View } from "nsh";
import { Kanban } from "ely-nsh";

const cards: [number, string][] = [
  [0, "Balance the drums"], [0, "Print stems"],
  [1, "Automate the lead"], [1, "Set the snare reverb"], [1, "Tune the bass"],
  [2, "Record the kick"], [2, "Route the main out"],
];
const start = ["To do", "Doing", "Done"].map((title, c) => ({
  title,
  cards: cards.filter(([at]) => at === c).map(([, t]) => ({ id: t, title: t })),
}));

export default function KanbanDemo() {
  const columns = signal(start);
  const move = (card: string, column: number, index: number) => {
    const moved = columns().flatMap((c) => c.cards).find((k) => k.id === card)!;
    const next = columns().map((c) => ({ ...c, cards: c.cards.filter((k) => k.id !== card) }));
    next[column].cards.splice(index, 0, moved);
    columns.set(next);
  };
  return (
    <View class="w-full max-w-[960px]">
      <Kanban label="Mix tasks" columns={columns()} onMove={({ value }) => move(value.card, value.column, value.index)} />
    </View>
  );
}
